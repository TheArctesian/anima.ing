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

type Head = (
    Uuid,
    String,
    DateTime<Utc>,
    String,
    Option<Uuid>,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
    Option<Uuid>,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
    Vec<Uuid>,
);

const HEAD: &str = "SELECT id, version, started_at, actor_kind, first_device_id, paused_at, \
     stopped_at, stopped_for, rolled_back_at, finished_at, continued_after FROM rollout.rollouts";

async fn with_steps(conn: &mut PgConnection, heads: Vec<Head>) -> Result<Vec<Recorded>, sqlx::Error> {
    let ids: Vec<Uuid> = heads.iter().map(|head| head.0).collect();
    let steps: Vec<(Uuid, Vec<Uuid>, Option<DateTime<Utc>>, Option<DateTime<Utc>>)> =
        sqlx::query_as(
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
            let (id, version, started_at, actor, first, paused, stopped, stopped_for, back, done, after) =
                head;
            Some(Recorded {
                id: RolloutId::from(id),
                version: version.parse().ok()?,
                started_at,
                automatic: actor == "hub",
                first_device: first.map(DeviceId::from),
                paused_at: paused,
                stopped_at: stopped,
                stopped_for: stopped_for.map(DeviceId::from),
                rolled_back_at: back,
                finished_at: done,
                continued_after: devices(after),
                steps: steps
                    .iter()
                    .filter(|step| step.0 == id)
                    .map(|step| Step {
                        machines: devices(step.1.clone()),
                        started_at: step.2,
                        good_at: step.3,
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

/// One rollout, locked for the change of its transaction.
///
/// # Errors
///
/// The database failed.
pub async fn by_id(conn: &mut PgConnection, id: RolloutId) -> Result<Option<Recorded>, sqlx::Error> {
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

/// Keeps a new rollout and finishes each open one before it, so one rollout runs at a time.
/// `None` when the hub already started an automatic rollout of this version (ROL-050).
///
/// # Errors
///
/// The database failed.
pub async fn begin(
    conn: &mut PgConnection,
    begun: Begun<'_>,
    now: DateTime<Utc>,
) -> Result<Option<RolloutId>, sqlx::Error> {
    let id = RolloutId::from(Uuid::now_v7());
    let inserted = sqlx::query(
        "INSERT INTO rollout.rollouts (id, version, started_at, actor_kind, first_device_id) \
         VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(begun.version.to_string())
    .bind(now)
    .bind(if begun.automatic { "hub" } else { "user" })
    .bind(begun.first_device)
    .execute(&mut *conn)
    .await?;
    if inserted.rows_affected() == 0 {
        return Ok(None);
    }
    sqlx::query(
        "UPDATE rollout.rollouts SET finished_at = $2 WHERE id <> $1 AND finished_at IS NULL \
             AND rolled_back_at IS NULL AND stopped_at IS NULL",
    )
    .bind(id)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    for (position, machines) in begun.steps.iter().enumerate() {
        sqlx::query("INSERT INTO rollout.steps (rollout_id, position, machines) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(i32::try_from(position).unwrap_or(i32::MAX))
            .bind(machines)
            .execute(&mut *conn)
            .await?;
    }
    Ok(Some(id))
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

/// Keeps one change of where the rollout `id` is.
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
    query.execute(conn).await?;
    Ok(())
}

/// A change of one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepMark {
    Started(usize),
    Good(usize),
}

/// Keeps the start or the good end of one step (ROL-026).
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
         WHERE rollout_id = $1 AND position = $2"
    ))
    .bind(id)
    .bind(i32::try_from(position).unwrap_or(i32::MAX))
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}
