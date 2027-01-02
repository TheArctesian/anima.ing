//! The record of one request that got a place (MGW-012). It is written once, when the request ends in any way: the
//! answer is complete, the provider fails, the hub refuses, or the caller goes away.

use std::{sync::Arc, time::Instant};

use sqlx::PgPool;

use super::{meter::Meter, refusal::Refusal, room::Place, upstream::Form};
use crate::{
    clock::Clock,
    fleet::{compute::model_address::cloud_use, events::process_log},
    ids::DeviceId,
};

pub(super) struct Receipt {
    db: PgPool,
    record: Option<cloud_use::CloudUse>,
    started: Instant,
    meter: Option<Meter>,
    /// The place of the request at the hub, until the request ends.
    pub place: Place,
}

impl Receipt {
    pub fn start(
        db: &PgPool,
        clock: &Arc<dyn Clock>,
        (device, form): (DeviceId, Form),
        place: Place,
    ) -> Self {
        let record = cloud_use::CloudUse {
            computer: device,
            started_at: clock.now(),
            duration_ms: 0,
            first_byte_ms: None,
            endpoint: form.as_str(),
            upstream: None,
            model: None,
            input_tokens: None,
            output_tokens: None,
            cache_read_tokens: None,
            cache_write_tokens: None,
            // What is true when nothing else is said before the end.
            outcome: "cancelled",
        };
        Self {
            db: db.clone(),
            record: Some(record),
            started: Instant::now(),
            meter: None,
            place,
        }
    }

    fn elapsed(&self) -> i64 {
        i64::try_from(self.started.elapsed().as_millis()).unwrap_or(i64::MAX)
    }

    /// The names that the operator chose, never the text of the request.
    pub fn of(&mut self, upstream: &str, model: &str) {
        if let Some(record) = &mut self.record {
            record.upstream = Some(upstream.to_owned());
            record.model = Some(model.to_owned());
        }
    }

    pub fn refused(&mut self, refusal: Refusal) {
        self.ended(refusal.code);
    }

    /// An answer of the provider starts; `stream` when it comes as events.
    pub fn answered(&mut self, stream: bool) {
        let now = self.elapsed();
        self.meter = Some(Meter::new(stream));
        if let Some(record) = &mut self.record {
            record.first_byte_ms = Some(now);
        }
    }

    pub fn pass(&mut self, part: &[u8]) {
        if let Some(meter) = &mut self.meter {
            meter.pass(part);
        }
    }

    pub fn ended(&mut self, outcome: &'static str) {
        if let Some(record) = &mut self.record {
            record.outcome = outcome;
        }
    }
}

impl Drop for Receipt {
    fn drop(&mut self) {
        let duration = self.elapsed();
        let Some(mut record) = self.record.take() else {
            return;
        };
        record.duration_ms = duration;
        if let Some(mut meter) = self.meter.take() {
            let tokens = meter.end();
            (record.input_tokens, record.output_tokens) = (tokens.input, tokens.output);
            record.cache_read_tokens = tokens.cache_read;
            record.cache_write_tokens = tokens.cache_written;
            // A program can close the connection as soon as it has the last event.
            if record.outcome == "cancelled" && meter.complete() {
                record.outcome = "done";
            }
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let db = self.db.clone();
        runtime.spawn(async move {
            if let Err(error) = cloud_use::record(&db, &record).await {
                process_log::log_failure(
                    &crate::api_errors::internal(error)
                        .into_server_error(async_graphql::Pos::default()),
                );
            }
        });
    }
}
