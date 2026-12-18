//! The continuity check that H171 proposes, as a disposable model. No Hub runs this code.
//! Delete it when the real check and its tests land.
//!
//! The Hub part reads only `jobs.jobs`, which each Hub writer keeps, old or new. The machine
//! part stands for a proposed signed claim member that the machine keeps on its own disk,
//! outside each restore of the Hub. The check can only withhold the existing read.

use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

/// The latest receipt that the Hub received from the machine for one installation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Receipt {
    Running(Uuid),
    Finished(Uuid, i64),
}

impl Receipt {
    pub(super) fn running(item: &Value) -> Self {
        Self::Running(job(item))
    }

    pub(super) fn finished(item: &Value) -> Self {
        let attempt = item["attempt"].as_i64().expect("an attempt");
        Self::Finished(job(item), attempt)
    }
}

fn job(item: &Value) -> Uuid {
    item["id"]
        .as_str()
        .and_then(|id| id.parse().ok())
        .expect("a job UUID")
}

/// Why the proposed check returns no proof. Each value is a proposed structured reason.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Withheld {
    NoRepositoryApply,
    WorkPending,
    LaterWork,
    MachineUnconfirmed,
    MachineDiffers,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    Verified(String),
    Withheld(Withheld),
}

/// The job ledger as each writer leaves it, for the job that the H87 record names. Work that
/// was claimed at the same time or with no claim time counts as later work. So does a settled
/// job that the ledger does not hold: the H87 record has no foreign key to `jobs.jobs`.
const LEDGER: &str = "SELECT source.job_id, source.attempt,
    EXISTS (SELECT FROM jobs.jobs AS work
            WHERE work.kind = 'host' AND work.machine_id = source.device_id
              AND work.parameters->>'application' = source.application_id::text
              AND work.state IN ('claimed', 'preparing', 'running', 'finishing')),
    NOT EXISTS (SELECT FROM jobs.jobs AS settled WHERE settled.id = source.job_id
                  AND settled.kind = 'host')
    OR EXISTS (SELECT FROM jobs.jobs AS later JOIN jobs.jobs AS settled ON settled.id = source.job_id
            WHERE later.id <> settled.id AND later.kind = 'host'
              AND later.machine_id = source.device_id
              AND later.parameters->>'application' = source.application_id::text
              AND later.attempt > 0
              AND (later.claimed_at IS NULL OR settled.claimed_at IS NULL
                   OR later.claimed_at >= settled.claimed_at))
    FROM jobs.application_repository_source AS source
    WHERE source.application_id = $1::uuid AND source.device_id = $2::uuid";

/// Add the proposed conditions to `read`, the result of the existing H87 read.
pub(super) async fn verdict(
    pool: &PgPool,
    (app, device): (&str, &str),
    (read, machine): (&Value, Option<Receipt>),
) -> Verdict {
    let Some(commit) = read["commit"].as_str() else {
        return Verdict::Withheld(Withheld::NoRepositoryApply);
    };
    let (settled, attempt, pending, later): (Uuid, i64, bool, bool) = sqlx::query_as(LEDGER)
        .bind(app)
        .bind(device)
        .fetch_one(pool)
        .await
        .unwrap();
    let withheld = if pending {
        Withheld::WorkPending
    } else if later {
        Withheld::LaterWork
    } else {
        match machine {
            None => Withheld::MachineUnconfirmed,
            Some(Receipt::Running(_)) => Withheld::WorkPending,
            Some(Receipt::Finished(job, run)) if (job, run) == (settled, attempt) => {
                return Verdict::Verified(commit.to_owned());
            }
            Some(Receipt::Finished(..)) => Withheld::MachineDiffers,
        }
    };
    Verdict::Withheld(withheld)
}

/// Copy what a backup of the Hub holds for its host work, in a disposable schema.
pub(super) async fn back_up(pool: &PgPool) {
    for statement in [
        "CREATE SCHEMA h171_backup",
        "CREATE TABLE h171_backup.settings AS TABLE jobs.application_configuration",
        "CREATE TABLE h171_backup.source AS TABLE jobs.application_repository_source",
        "CREATE TABLE h171_backup.binding AS TABLE jobs.application_machines",
        "CREATE TABLE h171_backup.jobs AS SELECT * FROM jobs.jobs WHERE kind = 'host'",
    ] {
        sqlx::query(statement).execute(pool).await.unwrap();
    }
}

/// Restore only the H89 claim and the H87 record, as R-907 describes.
pub(super) async fn restore_records(pool: &PgPool) {
    for statement in [
        "DELETE FROM jobs.application_configuration",
        "INSERT INTO jobs.application_configuration TABLE h171_backup.settings",
        "DELETE FROM jobs.application_repository_source",
        "INSERT INTO jobs.application_repository_source TABLE h171_backup.source",
    ] {
        sqlx::query(statement).execute(pool).await.unwrap();
    }
}

/// Also restore the host job ledger and the bindings, as a restore of the database would.
pub(super) async fn restore_ledger(pool: &PgPool) {
    for statement in [
        "DELETE FROM jobs.jobs WHERE kind = 'host'
           AND id NOT IN (SELECT id FROM h171_backup.jobs)",
        "UPDATE jobs.jobs AS work SET state = old.state, attempt = old.attempt, lost = old.lost,
           device_id = old.device_id, last_device_id = old.last_device_id,
           refused_by = old.refused_by, lease_ends_at = old.lease_ends_at,
           claimed_at = old.claimed_at, stop_reason = old.stop_reason, reason = old.reason,
           result = old.result, log_end = old.log_end, state_changed_at = old.state_changed_at,
           ended_at = old.ended_at, progress = old.progress
         FROM h171_backup.jobs AS old WHERE work.id = old.id",
        "UPDATE jobs.application_machines AS binding SET history_known = old.history_known,
           history_installed = old.history_installed, history_ordinal = old.history_ordinal
         FROM h171_backup.binding AS old WHERE binding.application_id = old.application_id",
    ] {
        sqlx::query(statement).execute(pool).await.unwrap();
    }
}
