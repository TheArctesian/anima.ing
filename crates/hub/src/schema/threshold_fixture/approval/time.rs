//! The disposable Browser intent belongs to one trusted boot and cannot recover after a rewind.

use std::sync::Mutex;

use async_graphql::{Context, Result};
use chrono::{DateTime, Utc};
use ring::digest::{SHA256, digest};

use crate::{api_errors::schema_dependency, clock::continuous_tick, fleet::access};

use super::{super::authority, review_snapshot::changed};

pub(in crate::schema) struct ReviewTime {
    boot: Option<Boot>,
    observed: Mutex<Option<DateTime<Utc>>>,
}

struct Boot {
    nonce: [u8; 32],
    started_at: i64,
}

#[derive(Clone, Copy)]
pub(in crate::schema) struct Stamp {
    pub(in crate::schema) wall: DateTime<Utc>,
    pub(in crate::schema) elapsed_millis: u64,
}

impl Stamp {
    pub(in crate::schema) fn now(self) -> (DateTime<Utc>, u64) {
        (self.wall, self.elapsed_millis)
    }
}

impl ReviewTime {
    pub(in crate::schema) fn new() -> Self {
        let boot = if cfg!(any(test, feature = "test-support")) {
            access::random_bytes()
                .ok()
                .zip(continuous_tick())
                .map(|(nonce, started_at)| Boot { nonce, started_at })
        } else {
            None
        };
        Self {
            boot,
            observed: Mutex::new(None),
        }
    }

    pub(in crate::schema) fn sample(ctx: &Context<'_>) -> Result<Stamp> {
        let time = schema_dependency::<Self>(ctx)?;
        let mut observed = time.observed.lock().map_err(|_| changed())?;
        let wall = authority::clock(ctx)?.now();
        let boot = time.boot.as_ref().ok_or_else(changed)?;
        if observed.is_some_and(|previous| wall < previous) {
            return Err(changed());
        }
        *observed = Some(wall);
        let ticks = continuous_tick()
            .and_then(|current| current.checked_sub(boot.started_at))
            .and_then(|difference| u64::try_from(difference).ok())
            .ok_or_else(changed)?;
        let elapsed_millis = ticks / 1_000_000;
        Ok(Stamp {
            wall,
            elapsed_millis,
        })
    }

    pub(super) fn boot<'a>(ctx: &Context<'a>) -> Result<&'a [u8; 32]> {
        schema_dependency::<Self>(ctx)?
            .boot
            .as_ref()
            .map(|boot| &boot.nonce)
            .ok_or_else(changed)
    }
    pub(in crate::schema) fn fingerprint(ctx: &Context<'_>) -> Result<[u8; 32]> {
        digest(&SHA256, Self::boot(ctx)?)
            .as_ref()
            .try_into()
            .map_err(|_| changed())
    }
}
