//! `rollout.rollouts` and `rollout.steps`: each rollout, its steps and where it is, so that a
//! rollout goes on after a restart of the hub (ROL-023).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::super::{
    aim::{Phase, Planned},
    progress::{Pace, Rollout, Step},
};
use crate::{
    fleet::builds::Version,
    ids::{DeviceId, RolloutId},
};

/// The rollouts that the aim of a machine reads, newest first: an older one is ended by a newer one.
const READ_FOR_AIM: i64 = 20;

/// One stored rollout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub id: RolloutId,
    pub version: Version,
    pub started_at: DateTime<Utc>,
    /// The hub started it by itself (ROL-047).
    pub automatic: bool,
    pub first_device: Option<DeviceId>,
    pub paused_at: Option<DateTime<Utc>>,
    pub stopped_at: Option<DateTime<Utc>>,
    /// The machine that rolled back or refused and so halted the rollout (ROL-027); `None` when the
    /// operator stopped it.
    pub stopped_for: Option<DeviceId>,
    pub rolled_back_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub continued_after: Vec<DeviceId>,
    pub steps: Vec<Step>,
}

impl Recorded {
    /// A halt for a machine works as a pause until the operator continues (ROL-027): the started
    /// steps go on and no new one starts.
    #[must_use]
    pub const fn phase(&self) -> Phase {
        if self.rolled_back_at.is_some() {
            Phase::RolledBack
        } else if self.stopped_at.is_some() && self.stopped_for.is_none() {
            Phase::Stopped
        } else if self.finished_at.is_some() {
            Phase::Finished
        } else if self.paused_at.is_some() || self.stopped_for.is_some() {
            Phase::Paused
        } else {
            Phase::Running
        }
    }

    #[must_use]
    pub fn planned(&self) -> Planned {
        Planned {
            version: self.version,
            phase: self.phase(),
            steps: self.steps.clone(),
        }
    }

    #[must_use]
    pub fn rollout(&self) -> Rollout {
        Rollout {
            version: self.version,
            steps: self.steps.clone(),
            pace: if self.automatic {
                Pace::AUTOMATIC
            } else {
                Pace::PRESSED
            },
            continued_after: self.continued_after.clone(),
        }
    }
}

#[derive(sqlx::FromRow)]
struct Head {
    id: Uuid,
    version: String,
    started_at: DateTime<Utc>,
    actor_kind: String,
    first_device_id: Option<Uuid>,
    paused_at: Option<DateTime<Utc>>,
    stopped_at: Option<DateTime<Utc>>,
    stopped_for: Option<Uuid>,
    rolled_back_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
    continued_after: Vec<Uuid>,
}

#[derive(sqlx::FromRow)]
struct StepRow {
    rollout_id: Uuid,
    machines: Vec<Uuid>,
    started_at: Option<DateTime<Utc>>,
    good_at: Option<DateTime<Utc>>,
}

const HEAD: &str = "SELECT id, version, started_at, actor_kind, first_device_id, paused_at, \
     stopped_at, stopped_for, rolled_back_at, finished_at, continued_after FROM rollout.rollouts";

async fn with_steps(
    conn: &mut PgConnection,
    heads: Vec<Head>,
) -> Result<Vec<Recorded>, sqlx::Error> {
    let ids: Vec<Uuid> = heads.iter().map(|head| head.id).collect();
    let steps: Vec<StepRow> = sqlx::query_as(
        "SELECT rollout_id, machines, started_at, good_at FROM rollout.steps \
             WHERE rollout_id = ANY($1) ORDER BY rollout_id, position",
    )
    .bind(&ids)
    .fetch_all(conn)
    .await?;
    let devices = |ids: Vec<Uuid>| ids.into_iter().map(DeviceId::from).collect::<Vec<_>>();
    Ok(heads
        .into_iter()
        .filter_map(|head| {
            let id = head.id;
            Some(Recorded {
                id: RolloutId::from(id),
                version: head.version.parse().ok()?,
                started_at: head.started_at,
                automatic: head.actor_kind == "hub",
                first_device: head.first_device_id.map(DeviceId::from),
                paused_at: head.paused_at,
                stopped_at: head.stopped_at,
                stopped_for: head.stopped_for.map(DeviceId::from),
                rolled_back_at: head.rolled_back_at,
                finished_at: head.finished_at,
                continued_after: devices(head.continued_after),
                steps: steps
                    .iter()
                    .filter(|step| step.rollout_id == id)
                    .map(|step| Step {
                        machines: devices(step.machines.clone()),
                        started_at: step.started_at,
                        good_at: step.good_at,
                    })
                    .collect(),
            })
        })
        .collect())
}

/// The newest rollouts, newest first.
///
/// # Errors
///
/// The database failed.
pub async fn newest(db: &PgPool) -> Result<Vec<Recorded>, sqlx::Error> {
    let mut conn = db.acquire().await?;
    let heads: Vec<Head> = sqlx::query_as(&format!("{HEAD} ORDER BY started_at DESC LIMIT $1"))
        .bind(READ_FOR_AIM)
        .fetch_all(&mut *conn)
        .await?;
    with_steps(&mut conn, heads).await
}

/// True when a rollout of `version` ever started, by a press or by the hub, also one that is older
/// than the rollouts that [`newest`] reads: the hub starts a version by itself only when none did
/// (ROL-050).
///
/// # Errors
///
/// The database failed.
pub async fn ever_started(db: &PgPool, version: Version) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM rollout.rollouts WHERE version = $1)")
        .bind(version.to_string())
        .fetch_one(db)
        .await
}

/// One rollout, locked for the change of its transaction.
///
/// # Errors
///
/// The database failed.
pub async fn by_id(
    conn: &mut PgConnection,
    id: RolloutId,
) -> Result<Option<Recorded>, sqlx::Error> {
    let heads: Vec<Head> = sqlx::query_as(&format!("{HEAD} WHERE id = $1 FOR UPDATE"))
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(with_steps(conn, heads).await?.pop())
}

/// What a new rollout is.
#[derive(Clone, Debug)]
pub struct Begun<'a> {
    pub version: Version,
    pub automatic: bool,
    pub first_device: Option<DeviceId>,
    pub steps: &'a [Vec<DeviceId>],
}

/// What a start of a rollout did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    Opened(RolloutId),
    /// A rollout is open (running, paused or halted for a machine): one runs at a time.
    OneInProgress,
    /// The hub already started an automatic rollout of this version (ROL-050).
    AutomaticDone,
}

/// The open rollouts, as `rollouts_one_open` of migration 0940 counts them.
const OPEN: &str = "rolled_back_at IS NULL AND finished_at IS NULL \
     AND (stopped_at IS NULL OR stopped_for IS NOT NULL)";

/// True while a rollout is open, as [`begin`] checks it: a start now gets `OneInProgress`.
///
/// # Errors
///
/// The database failed.
pub async fn any_open(db: &PgPool) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(&format!(
        "SELECT EXISTS (SELECT 1 FROM rollout.rollouts WHERE {OPEN})"
    ))
    .fetch_one(db)
    .await
}

/// Keeps a new rollout with its steps when none is open. The check and the insert are in the
/// transaction of `conn`, and the unique indexes of migration 0940 refuse the second of two starts
/// at the same moment; after `OneInProgress` or `AutomaticDone` the caller drops the transaction.
///
/// # Errors
///
/// The database failed.
pub async fn begin(
    conn: &mut PgConnection,
    begun: Begun<'_>,
    now: DateTime<Utc>,
) -> Result<Opening, sqlx::Error> {
    let open: bool = sqlx::query_scalar(&format!(
        "SELECT EXISTS (SELECT 1 FROM rollout.rollouts WHERE {OPEN})"
    ))
    .fetch_one(&mut *conn)
    .await?;
    if open {
        return Ok(Opening::OneInProgress);
    }
    let id = RolloutId::from(Uuid::now_v7());
    let inserted = sqlx::query(
        "INSERT INTO rollout.rollouts (id, version, started_at, actor_kind, first_device_id) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(begun.version.to_string())
    .bind(now)
    .bind(if begun.automatic { "hub" } else { "user" })
    .bind(begun.first_device)
    .execute(&mut *conn)
    .await;
    if let Err(error) = inserted {
        return refused(error);
    }
    for (position, machines) in begun.steps.iter().enumerate() {
        sqlx::query(
            "INSERT INTO rollout.steps (rollout_id, position, machines) VALUES ($1, $2, $3)",
        )
        .bind(id)
        .bind(i32::try_from(position).unwrap_or(i32::MAX))
        .bind(machines)
        .execute(&mut *conn)
        .await?;
    }
    Ok(Opening::Opened(id))
}

/// The start that a unique index of migration 0940 refused; each other error as it is.
fn refused(error: sqlx::Error) -> Result<Opening, sqlx::Error> {
    let index = match &error {
        sqlx::Error::Database(database) if database.is_unique_violation() => {
            database.constraint().map(str::to_owned)
        }
        _ => None,
    };
    match index.as_deref() {
        Some("rollouts_one_open") => Ok(Opening::OneInProgress),
        Some("rollouts_automatic_once") => Ok(Opening::AutomaticDone),
        _ => Err(error),
    }
}

/// A change of where a rollout is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Paused(bool),
    /// The operator stopped it (ROL-027).
    Stopped,
    /// A machine rolled back or refused (ROL-027); kept once.
    HaltedFor(DeviceId),
    /// The operator continued after the machine of the halt.
    Continued,
    RolledBack,
    Finished,
}

/// Keeps one change of where the rollout `id` is; a stop and a rollback also forget the version
/// that the hub told the machines of the rollout (ROL-027).
///
/// # Errors
///
/// The database failed.
pub async fn mark(
    conn: &mut PgConnection,
    id: RolloutId,
    change: Mark,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    let sql = match change {
        Mark::Paused(true) => "paused_at = COALESCE(paused_at, $2)",
        Mark::Paused(false) => "paused_at = NULL",
        Mark::Stopped => "stopped_at = $2, stopped_by = 'operator', stopped_for = NULL",
        Mark::HaltedFor(_) => {
            "stopped_at = COALESCE(stopped_at, $2), stopped_by = COALESCE(stopped_by, 'machine'), \
             stopped_for = COALESCE(stopped_for, $3)"
        }
        Mark::Continued => {
            "continued_after = array_append(continued_after, stopped_for), stopped_at = NULL, \
             stopped_by = NULL, stopped_for = NULL, paused_at = NULL"
        }
        Mark::RolledBack => "rolled_back_at = COALESCE(rolled_back_at, $2)",
        Mark::Finished => "finished_at = COALESCE(finished_at, $2)",
    };
    let sql = format!("UPDATE rollout.rollouts SET {sql} WHERE id = $1");
    let query = sqlx::query(&sql).bind(id);
    let query = match change {
        Mark::Continued | Mark::Paused(false) => query,
        Mark::HaltedFor(device) => query.bind(now).bind(device),
        _ => query.bind(now),
    };
    query.execute(&mut *conn).await?;
    if matches!(change, Mark::Stopped | Mark::RolledBack) {
        super::machines::forget_told(conn, id).await?;
    }
    Ok(())
}

/// A change of one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepMark {
    Started(usize),
    Good(usize),
}

/// Keeps the start or the good end of one step (ROL-026), only while the rollout runs: a pause, a
/// stop, a halt or a rollback that came after the turn read the rollout wins (ROL-027, U11 review F6).
///
/// # Errors
///
/// The database failed.
pub async fn mark_step(
    db: &PgPool,
    id: RolloutId,
    change: StepMark,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    let (column, position) = match change {
        StepMark::Started(position) => ("started_at", position),
        StepMark::Good(position) => ("good_at", position),
    };
    sqlx::query(&format!(
        "UPDATE rollout.steps SET {column} = COALESCE({column}, $3) \
         WHERE rollout_id = $1 AND position = $2 \
         AND EXISTS (SELECT 1 FROM rollout.rollouts r WHERE r.id = $1 \
             AND r.paused_at IS NULL AND r.stopped_at IS NULL AND r.rolled_back_at IS NULL)"
    ))
    .bind(id)
    .bind(i32::try_from(position).unwrap_or(i32::MAX))
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}
