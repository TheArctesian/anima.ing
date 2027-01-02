//! Local usage receipts. Only resolved identifiers and measured counters leave the device.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde::Serialize;
use tokio::sync::{Notify, Semaphore};
use uuid::Uuid;

use crate::hub::Hub;

use super::hub::{self, Resolved, Route};
use super::protocol::Usage;

const CAPACITY: usize = 10_000;
const BATCH: usize = 100;
static NATIVE_REPORTS: Semaphore = Semaphore::const_new(64);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Record {
    id: Uuid,
    started_at: DateTime<Utc>,
    duration_ms: i32,
    first_byte_ms: Option<i32>,
    endpoint: &'static str,
    model: String,
    resolved: Option<Resolved>,
    node: Option<Uuid>,
    choice: Option<String>,
    waited_ms: i32,
    input_tokens: Option<i32>,
    output_tokens: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    decode_ms: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dispatch: Option<super::inventory::placement::Dispatch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    placement_version: Option<i32>,
    outcome: &'static str,
}

#[derive(Default)]
struct Pending {
    rows: VecDeque<Record>,
    dropped: i32,
}

#[derive(Default)]
pub(super) struct Queue {
    pending: Mutex<Pending>,
    full: Notify,
}

impl Queue {
    pub fn start(hub: Arc<Hub>) -> Arc<Self> {
        let queue = Arc::new(Self::default());
        tokio::spawn(Arc::clone(&queue).report(hub));
        queue
    }

    fn append(&self, record: Record) {
        let Ok(mut pending) = self.pending.lock() else {
            return;
        };
        // Leave space for the current retry batch.
        if pending.rows.len() == CAPACITY - BATCH {
            pending.rows.pop_front();
            pending.dropped = pending.dropped.saturating_add(1);
        }
        pending.rows.push_back(record);
        if pending.rows.len() >= BATCH {
            self.full.notify_one();
        }
    }

    fn batch(&self) -> Option<(Vec<Record>, i32)> {
        let mut pending = self.pending.lock().ok()?;
        let count = pending.rows.len().min(BATCH);
        (count != 0).then(|| {
            let records = pending.rows.drain(..count).collect();
            (records, std::mem::take(&mut pending.dropped))
        })
    }

    async fn report(self: Arc<Self>, hub: Arc<Hub>) {
        loop {
            tokio::select! {
                () = self.full.notified() => (),
                () = tokio::time::sleep(Duration::from_secs(10)) => (),
            }
            while let Some((records, dropped)) = self.batch() {
                let mut backoff = 10;
                while hub::report(&hub, &records, dropped).await.is_err() {
                    tokio::time::sleep(Duration::from_secs(backoff)).await;
                    backoff = (backoff * 2).min(60);
                }
            }
        }
    }
}

pub(super) enum Sink {
    Queue(Arc<Queue>),
    Native(Arc<Hub>),
    /// The hub carries the request and writes the record itself (MGW-012).
    Hub,
}

pub(super) struct Tracking {
    sink: Sink,
    started: Instant,
    record: Option<Record>,
}

impl Tracking {
    pub fn new(sink: Sink, endpoint: &'static str) -> Self {
        Self {
            sink,
            started: Instant::now(),
            record: Some(Record {
                id: Uuid::now_v7(),
                started_at: Utc::now(),
                duration_ms: 0,
                first_byte_ms: None,
                endpoint,
                model: "unknown".to_owned(),
                resolved: None,
                node: None,
                choice: None,
                waited_ms: 0,
                input_tokens: None,
                output_tokens: None,
                decode_ms: None,
                dispatch: None,
                placement_version: None,
                outcome: "cancelled",
            }),
        }
    }

    pub fn waited(&mut self) {
        if let Some(record) = self.record.as_mut() {
            record.waited_ms = milliseconds(self.started);
        }
    }
    pub fn routed(&mut self, route: &Route) {
        if let Some(record) = self.record.as_mut() {
            record.resolved.clone_from(&route.resolved);
            if let Some(resolved) = &record.resolved {
                record.model.clone_from(&resolved.model);
            }
            record.node = Some(route.node.id);
            record.choice = Some(route.choice.clone());
        }
    }

    pub fn placement(&mut self, server: &super::inventory::Server) {
        if let Some(record) = &mut self.record {
            record.placement_version = Some(1);
            record.dispatch.clone_from(&server.dispatch);
        }
    }

    pub fn first_byte(&mut self) {
        if let Some(record) = self.record.as_mut() {
            record
                .first_byte_ms
                .get_or_insert_with(|| milliseconds(self.started));
        }
    }

    pub fn emitted(&mut self, line: &[u8], usage: Usage) {
        self.first_byte();
        if line.trim_ascii() == b"data: [DONE]" {
            self.finish("done", usage);
        }
    }

    pub fn finish(&mut self, outcome: &'static str, usage: Usage) {
        if let Some(record) = self.record.as_mut() {
            record.outcome = outcome;
            record.decode_ms = usage.decode_ms();
            record.input_tokens = usage.input.and_then(|value| i32::try_from(value).ok());
            record.output_tokens = usage.output.and_then(|value| i32::try_from(value).ok());
        }
        self.emit();
    }

    fn emit(&mut self) {
        let Some(mut record) = self.record.take() else {
            return;
        };
        record.duration_ms = milliseconds(self.started);
        match &self.sink {
            Sink::Hub => {}
            Sink::Queue(queue) => queue.append(record),
            Sink::Native(hub) => {
                let Ok(permit) = NATIVE_REPORTS.try_acquire() else {
                    return;
                };
                let hub = Arc::clone(hub);
                tokio::spawn(async move {
                    let _permit = permit;
                    let _ = hub::report(&hub, &[record], 0).await;
                });
            }
        }
    }
}

impl Drop for Tracking {
    fn drop(&mut self) {
        self.emit();
    }
}

fn milliseconds(start: Instant) -> i32 {
    i32::try_from(start.elapsed().as_millis()).unwrap_or(i32::MAX)
}
