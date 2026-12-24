//! `rollout.machines`: what the newest batch of each machine said, the hold of the operator, what
//! the hub told it, and an open "Try again" (K2 0940).

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{BatchUpdate, Switch, TryResult};
use sqlx::{PgConnection, PgPool};

use super::{
    super::{
        aim::{Again, try_text},
        model::{Machine, Outcome, Reach, Said, Try},
        said::{cause, target_named},
    },
    cause_of, cause_text,
};
use crate::{
    fleet::builds::Version,
    ids::{DeviceId, RolloutId},
};

/// Three push intervals with no batch: the metrics of the device are stale (MET-018).
const STALE_AFTER: TimeDelta = TimeDelta::seconds(30);

/// What one accepted batch says that the rules of a rollout read.
#[derive(Clone, Copy, Debug)]
pub struct Arrival<'a> {
    /// `daemonVersion` of the batch.
    pub installed: Option<&'a str>,
    /// `daemonBuild.updater` is `anima_os` (AOS-030).
    pub anima_os: bool,
    /// The `update` member (K8 Section 8.1); `None` for a daemon with no update function.
    pub update: Option<&'a BatchUpdate>,
}

/// The stored facts of one machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub device: DeviceId,
    pub batch_at: Option<DateTime<Utc>>,
    pub installed: Option<Version>,
    pub anima_os: bool,
    pub said: Option<Said>,
    pub held: bool,
    pub told: Option<Version>,
    pub again: Option<Again>,
}

impl Recorded {
    /// The machine as the rules read it at `now`; `token_ended` from the daemon token (MET-013).
    #[must_use]
    pub fn machine(&self, now: DateTime<Utc>, token_ended: bool) -> Machine {
        let fresh = self.batch_at.is_some_and(|at| now - at <= STALE_AFTER);
        let reach = match (token_ended, fresh) {
            (true, _) => Reach::TokenEnded,
            (false, true) => Reach::Connected,
            (false, false) => Reach::NotConnected,
        };
        Machine {
            device: self.device,
            installed: self.installed,
            reach,
            with_hub: false,
            held: self.held,
            said: self.said,
        }
    }
}

#[derive(sqlx::FromRow)]
struct Row {
    device_id: DeviceId,
    batch_at: Option<DateTime<Utc>>,
    installed: Option<String>,
    anima_os: bool,
    said: bool,
    target: Option<String>,
    switch_on: Option<bool>,
    previous: Option<String>,
    busy: Option<bool>,
    last_version: Option<String>,
    last_result: Option<String>,
    last_cause: Option<String>,
    last_tries: Option<i16>,
    held: bool,
    told: Option<String>,
    again_version: Option<String>,
    again_sent_at: Option<DateTime<Utc>>,
    again_from: Option<String>,
}

const COLUMNS: &str = "device_id, batch_at, installed, anima_os, said, target, switch_on, previous, \
     busy, last_version, last_result, last_cause, last_tries, held, told, again_version, \
     again_sent_at, again_from";

fn version(text: Option<&str>) -> Option<Version> {
    text.and_then(|text| text.parse().ok())
}

impl Row {
    fn last(&self) -> Option<Try> {
        let cause = cause_of(self.last_cause.as_deref().unwrap_or("failed"));
        let outcome = match self.last_result.as_deref()? {
            "installed" => Outcome::Installed,
            "rolled_back" => Outcome::RolledBack(cause),
            _ => Outcome::Refused(cause),
        };
        Some(Try {
            version: version(self.last_version.as_deref())?,
            outcome,
            tries: u8::try_from(self.last_tries?).ok()?,
        })
    }

    fn recorded(self) -> Recorded {
        let said = self.said.then(|| Said {
            target: self.target.as_deref().and_then(target_named),
            switch_on: self.switch_on.unwrap_or(false),
            previous: version(self.previous.as_deref()),
            busy: self.busy.unwrap_or(false),
            last: self.last(),
        });
        let again = version(self.again_version.as_deref()).map(|version| Again {
            version,
            from: self.again_from.clone().unwrap_or_default(),
            sent_at: self.again_sent_at,
        });
        Recorded {
            device: self.device_id,
            batch_at: self.batch_at,
            installed: version(self.installed.as_deref()),
            anima_os: self.anima_os,
            said,
            held: self.held,
            told: version(self.told.as_deref()),
            again,
        }
    }
}

const fn result_text(result: TryResult) -> &'static str {
    match result {
        TryResult::Installed => "installed",
        TryResult::RolledBack => "rolled_back",
        TryResult::Refused => "refused",
    }
}

/// Keeps what the batch taken at `at` said, in the push transaction, and gives the facts before
/// it. An earlier batch that commits later leaves the newer facts, as `daemon_version`.
///
/// # Errors
///
/// The database failed.
pub async fn record(
    conn: &mut PgConnection,
    device: DeviceId,
    arrival: Arrival<'_>,
    at: DateTime<Utc>,
) -> Result<Option<Recorded>, sqlx::Error> {
    let before = read_in(&mut *conn, device, true).await?;
    let update = arrival.update;
    let last = update.and_then(|update| update.last.as_ref());
    sqlx::query(
        "INSERT INTO rollout.machines (device_id, batch_at, installed, anima_os, said, target, \
             switch_on, previous, busy, last_version, last_result, last_cause, last_tries) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) \
         ON CONFLICT (device_id) DO UPDATE SET batch_at = EXCLUDED.batch_at, \
             installed = EXCLUDED.installed, anima_os = EXCLUDED.anima_os, said = EXCLUDED.said, \
             target = EXCLUDED.target, switch_on = EXCLUDED.switch_on, \
             previous = EXCLUDED.previous, busy = EXCLUDED.busy, \
             last_version = EXCLUDED.last_version, last_result = EXCLUDED.last_result, \
             last_cause = EXCLUDED.last_cause, last_tries = EXCLUDED.last_tries \
         WHERE rollout.machines.batch_at IS NULL OR rollout.machines.batch_at <= EXCLUDED.batch_at",
    )
    .bind(device)
    .bind(at)
    .bind(arrival.installed)
    .bind(arrival.anima_os)
    .bind(update.is_some())
    .bind(update.map(|update| update.target.as_str()))
    .bind(update.map(|update| update.switch == Switch::On))
    .bind(update.and_then(|update| update.previous.as_deref()))
    .bind(update.map(|update| update.busy))
    .bind(last.map(|last| last.version.as_str()))
    .bind(last.map(|last| result_text(last.result)))
    .bind(
        last.and_then(|last| last.cause)
            .map(|code| cause_text(cause(code))),
    )
    .bind(last.map(|last| i16::from(last.tries)))
    .execute(conn)
    .await?;
    Ok(before)
}

async fn read_in(
    conn: &mut PgConnection,
    device: DeviceId,
    lock: bool,
) -> Result<Option<Recorded>, sqlx::Error> {
    let lock = if lock { " FOR UPDATE" } else { "" };
    let row: Option<Row> = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM rollout.machines WHERE device_id = $1{lock}"
    ))
    .bind(device)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(Row::recorded))
}

/// The stored facts of `device`; `None` when its daemon never pushed and no operator held it.
///
/// # Errors
///
/// The database failed.
pub async fn machine(db: &PgPool, device: DeviceId) -> Result<Option<Recorded>, sqlx::Error> {
    let mut conn = db.acquire().await?;
    read_in(&mut conn, device, false).await
}

/// The stored facts of `device`, read in the transaction of `conn`.
///
/// # Errors
///
/// The database failed.
pub async fn machine_in(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Option<Recorded>, sqlx::Error> {
    read_in(conn, device, false).await
}

/// The stored facts of each of `devices` that has a row, in one query.
///
/// # Errors
///
/// The database failed.
pub async fn machines_of(db: &PgPool, devices: &[DeviceId]) -> Result<Vec<Recorded>, sqlx::Error> {
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM rollout.machines WHERE device_id = ANY($1)"
    ))
    .bind(devices)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(Row::recorded).collect())
}

/// The stored facts of each machine.
///
/// # Errors
///
/// The database failed.
pub async fn machines(db: &PgPool) -> Result<Vec<Recorded>, sqlx::Error> {
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM rollout.machines ORDER BY device_id"
    ))
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(Row::recorded).collect())
}

/// Keeps what the hub tells `device` now (`None`: nothing), marks the first answer that carries `again`, and ends a
/// spent "Try again" (`again_spent`).
///
/// # Errors
///
/// The database failed.
pub async fn told(
    db: &PgPool,
    device: DeviceId,
    (version, sends_again, again_ended): (Option<Version>, bool, bool),
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE rollout.machines SET told = $2, \
             again_sent_at = CASE WHEN $3 AND again_sent_at IS NULL THEN $4 ELSE again_sent_at END \
         WHERE device_id = $1",
    )
    .bind(device)
    .bind(version.map(|version| version.to_string()))
    .bind(sends_again)
    .bind(now)
    .execute(db)
    .await?;
    if again_ended {
        sqlx::query(END_AGAIN).bind(device).execute(db).await?;
    }
    Ok(())
}

/// Ends the "Try again" of a machine (ROL-032).
const END_AGAIN: &str = "UPDATE rollout.machines SET again_version = NULL, again_asked_at = NULL, \
     again_sent_at = NULL, again_from = NULL WHERE device_id = $1";

/// Ends the "Try again" of `version` of `device` once an answer carried `again`: the machine asks
/// for the record of that version, so it makes its new try now (ROL-032). A press that came after
/// that answer has no `again_sent_at` yet and stays.
///
/// # Errors
///
/// The database failed.
pub async fn spend_again(
    db: &PgPool,
    device: DeviceId,
    version: Version,
) -> Result<(), sqlx::Error> {
    sqlx::query(&format!(
        "{END_AGAIN} AND again_version = $2 AND again_sent_at IS NOT NULL"
    ))
    .bind(device)
    .bind(version.to_string())
    .execute(db)
    .await?;
    Ok(())
}

/// Holds `device` out of each rollout, or lets it in again (ROL-028), in the transaction of the
/// audit entry. A device that never pushed gets a row. A hold forgets what the hub told the
/// device, so no update route serves it that version before its next push.
///
/// # Errors
///
/// The database failed.
pub async fn hold(
    conn: &mut PgConnection,
    device: DeviceId,
    held: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO rollout.machines (device_id, held) VALUES ($1, $2) \
         ON CONFLICT (device_id) DO UPDATE SET held = EXCLUDED.held, \
             told = CASE WHEN EXCLUDED.held THEN NULL ELSE rollout.machines.told END",
    )
    .bind(device)
    .bind(held)
    .execute(conn)
    .await?;
    Ok(())
}

/// Forgets the version of the rollout `id` that the hub told each machine of its steps, in the
/// transaction of a stop or a rollback, so no update route serves it before the next push tells
/// again from the rules (ROL-027).
///
/// # Errors
///
/// The database failed.
pub(super) async fn forget_told(conn: &mut PgConnection, id: RolloutId) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE rollout.machines m SET told = NULL FROM rollout.rollouts r \
         WHERE r.id = $1 AND m.told = r.version AND m.device_id IN \
             (SELECT unnest(s.machines) FROM rollout.steps s WHERE s.rollout_id = $1)",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Opens a "Try again" of the version of the newest try of `device` (ROL-032); `None` when the
/// machine has no try to repeat.
///
/// # Errors
///
/// The database failed.
pub async fn ask_again(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Option<Version>, sqlx::Error> {
    let Some(recorded) = read_in(&mut *conn, device, true).await? else {
        return Ok(None);
    };
    let Some(last) = recorded.said.and_then(|said| said.last) else {
        return Ok(None);
    };
    if last.outcome == Outcome::Installed {
        return Ok(None);
    }
    sqlx::query(
        "UPDATE rollout.machines SET again_version = $2, again_asked_at = $3, \
             again_sent_at = NULL, again_from = $4 WHERE device_id = $1",
    )
    .bind(device)
    .bind(last.version.to_string())
    .bind(now)
    .bind(try_text(Some(last)))
    .execute(conn)
    .await?;
    Ok(Some(last.version))
}
