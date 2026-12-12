//! The disposable Browser intent belongs to one trusted boot and cannot recover after a rewind.

use std::{sync::Mutex, time::Instant};

use async_graphql::{Context, Result};
use chrono::{DateTime, Utc};

use crate::{api_errors::schema_dependency, fleet::access};

use super::{super::authority, review_snapshot::changed};

pub(in crate::schema) struct ReviewTime {
    boot: Option<[u8; 32]>,
    started_at: Instant,
    observed: Mutex<Option<DateTime<Utc>>>,
}

#[derive(Clone, Copy)]
pub(super) struct Stamp {
    pub(super) wall: DateTime<Utc>,
    pub(super) elapsed_millis: u64,
}

impl ReviewTime {
    pub(in crate::schema) fn new() -> Self {
        let boot = if cfg!(any(test, feature = "test-support")) {
            access::random_bytes().ok()
        } else {
            None
        };
        Self {
            boot,
            started_at: Instant::now(),
            observed: Mutex::new(None),
        }
    }

    pub(super) fn sample(ctx: &Context<'_>) -> Result<Stamp> {
        let time = schema_dependency::<Self>(ctx)?;
        let mut observed = time.observed.lock().map_err(|_| changed())?;
        let wall = authority::clock(ctx)?.now();
        if time.boot.is_none() || observed.is_some_and(|previous| wall < previous) {
            return Err(changed());
        }
        *observed = Some(wall);
        let elapsed_millis =
            u64::try_from(time.started_at.elapsed().as_millis()).map_err(|_| changed())?;
        Ok(Stamp {
            wall,
            elapsed_millis,
        })
    }

    pub(super) fn boot<'a>(ctx: &Context<'a>) -> Result<&'a [u8; 32]> {
        schema_dependency::<Self>(ctx)?
            .boot
            .as_ref()
            .ok_or_else(changed)
    }
}
