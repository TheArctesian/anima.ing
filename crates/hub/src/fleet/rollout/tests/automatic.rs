//! The automatic update of machines through the minute pass, with PostgreSQL (ROL-046 to ROL-050):
//! the setting "Update automatically" (`setting`), the waits of an automatic rollout (`pace`), its
//! window (`window`), the hold of an open one while the setting is "Off" (`held`), the notification
//! of a halt (`notified`) and one automatic rollout for each release (`once`). Each machine is a
//! device of the devices fixture whose daemon pushes as a test says, and the hub runs the release
//! that it holds.

mod held;
mod notified;
mod once;
mod pace;
mod setting;
mod window;

use chrono::{DateTime, SubsecRound as _, Utc};
use daemon_core::wire::BatchUpdate;
use serde_json::json;
use sqlx::PgPool;

use super::{NEW, OLD, release, version};
use crate::{
    fleet::{
        events::Bus,
        rollout::{
            Error,
            running::advance::{Tick, advance},
            store::{self, Arrival, Held, RecordedRollout},
        },
    },
    ids::DeviceId,
};

/// A device of the devices fixture: a row of `rollout.machines` needs its device.
fn fixture_device(number: u8) -> DeviceId {
    format!("0190a000-0000-7000-8002-0000000000{number:02}")
        .parse()
        .unwrap()
}

/// The time at which a test starts, in whole seconds, so that each time that the database keeps
/// reads back the same. It is near the clock of the computer: the database keeps heartbeats only
/// in the partitions of the days around today (DB-004).
fn start_time() -> DateTime<Utc> {
    Utc::now().trunc_subsecs(0)
}

/// What the daemon of a machine says in a batch of the release `NEW`.
#[derive(Clone, Copy, Debug)]
enum Batch {
    /// It runs `OLD` and tried no update.
    Before,
    /// It runs `NEW`, which passed its check.
    Installed,
    /// Its try of `NEW` failed its check, and it went back to `OLD` by itself.
    RolledBack,
}

/// `device` pushes a batch at `at` that says `batch`, with updates switched on.
async fn push(pool: &PgPool, device: DeviceId, batch: Batch, at: DateTime<Utc>) {
    let mut member = json!({ "target": "linux-x86_64", "switch": "on", "busy": false });
    let installed = match batch {
        Batch::Before => OLD,
        Batch::Installed => {
            member["last"] = json!({ "version": NEW, "result": "installed", "tries": 1 });
            NEW
        }
        Batch::RolledBack => {
            member["last"] = json!({
                "version": NEW, "result": "rolled_back", "cause": "no_check", "tries": 1,
            });
            OLD
        }
    };
    let update: BatchUpdate = serde_json::from_value(member).unwrap();
    let arrival = Arrival {
        installed: Some(installed),
        anima_os: false,
        update: Some(&update),
    };
    let mut conn = pool.acquire().await.unwrap();
    store::record(&mut conn, device, arrival, at).await.unwrap();
}

/// The hub holds a checked release of `NEW` that an automatic rollout may take (ROL-036).
async fn hold_new(pool: &PgPool, at: DateTime<Utc>) {
    let held = Held {
        release: release(NEW, "0.1.0"),
        restore_needed: false,
        size: 4,
    };
    store::replace(pool, &[held], at).await.unwrap();
}

/// One minute pass at `now` of a hub that runs `NEW`.
async fn pass(pool: &PgPool, now: DateTime<Utc>) -> Result<(), Error> {
    let tick = Tick {
        now,
        hub_version: Some(version(NEW)),
        sending: Vec::new(),
    };
    advance(pool, &Bus::new(16), tick).await
}

/// The rollouts, newest first.
async fn rollouts(pool: &PgPool) -> Vec<RecordedRollout> {
    store::newest(pool).await.unwrap()
}

/// When each step of the newest rollout started; empty when there is no rollout.
async fn started(pool: &PgPool) -> Vec<Option<DateTime<Utc>>> {
    rollouts(pool)
        .await
        .first()
        .map_or_else(Vec::new, |newest| {
            newest.steps.iter().map(|step| step.started_at).collect()
        })
}

/// The automatic rollouts of `NEW`, and the audit entries of their starts (ROL-022, ROL-052).
async fn automatic_of_new(pool: &PgPool) -> (i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM rollout.rollouts WHERE actor_kind = 'hub' \
             AND version = $1), \
         (SELECT count(*) FROM events.audit_log WHERE target_id = 'updates.rollout' \
             AND change->>'version' = $1 AND (change->>'automatic')::boolean)",
    )
    .bind(NEW)
    .fetch_one(pool)
    .await
    .unwrap()
}
