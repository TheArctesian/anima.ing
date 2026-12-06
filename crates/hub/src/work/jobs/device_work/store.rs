//! Queue bindings for the account and lease generation authorized by the device domain.

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{DeviceReport, DeviceScope, WorkOs, WorkState, WorkType};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use super::super::store::job_row::{JobRow, SELECT_JOB};
use crate::{
    ids::{DeviceId, JobId, OperatorId},
    work::jobs::{Error, Job},
};

const WAIT: TimeDelta = TimeDelta::minutes(10);
// K8 reannounces unchanged inventory every 24 hours.
const INVENTORY_AGE: TimeDelta = TimeDelta::hours(25);

pub(in crate::work::jobs) async fn bind(
    conn: &mut PgConnection,
    job: &Job,
    account: OperatorId,
    scope: DeviceScope,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO jobs.device_work (job_id, account_id, lease_id, generation, work_type)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(job.id)
    .bind(account)
    .bind(scope.lease)
    .bind(i32::from(scope.generation))
    .bind(job.asked.work_type.as_str())
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::work::jobs) async fn existing(
    conn: &mut PgConnection,
    account: OperatorId,
    scope: DeviceScope,
    kind: WorkType,
) -> Result<Option<JobId>, Error> {
    Ok(sqlx::query_scalar(
        "SELECT job_id FROM jobs.device_work
         WHERE account_id = $1 AND lease_id = $2 AND generation = $3 AND work_type = $4",
    )
    .bind(account)
    .bind(scope.lease)
    .bind(i32::from(scope.generation))
    .bind(kind.as_str())
    .fetch_optional(conn)
    .await?)
}

pub(in crate::work::jobs) async fn busy(
    conn: &mut PgConnection,
    account: OperatorId,
    node: DeviceId,
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (
           SELECT 1 FROM jobs.device_work binding JOIN jobs.jobs job ON job.id = binding.job_id
           WHERE binding.account_id = $1 AND job.device_id = $2 AND job.lease_ends_at IS NOT NULL
         )",
    )
    .bind(account)
    .bind(node)
    .fetch_one(conn)
    .await?)
}

const APPLE_PLACEMENT: &str = "
    ($6 = 'macos' AND parameters -> 'spec' ->> 'kind' = 'ios_simulator'
        AND inventory.mobile_tools -> 'apple' -> 'simulatorRuntimes' ->> 'state' = 'read'
        AND inventory.mobile_tools -> 'apple' -> 'deviceTypes' ->> 'state' = 'read'
        AND (inventory.mobile_tools -> 'apple' -> 'simulatorRuntimes' -> 'entries') @> jsonb_build_array(
          jsonb_build_object('identifier', parameters -> 'spec' -> 'runtime', 'available', true)
        )
        AND (inventory.mobile_tools -> 'apple' -> 'deviceTypes' -> 'entries') @> jsonb_build_array(
          jsonb_build_object('identifier', parameters -> 'spec' -> 'device_type')
        )
    )";

// Linux's device worker advertises only after initializing the Android adapter.
const ANDROID_PLACEMENT: &str = "
    ($6 = 'linux' AND parameters -> 'spec' ->> 'kind' = 'android_emulator'
        AND EXISTS (
          SELECT 1 FROM jobs.android_emulator_offers offers
          WHERE offers.account_id = $1 AND offers.device_id = $2 AND offers.expires_at > $7
            AND offers.pairs @> jsonb_build_array(jsonb_build_object(
              'image', parameters -> 'spec' -> 'image', 'deviceType', parameters -> 'spec' -> 'device_type'
            ))
        )
        AND inventory.mobile_tools -> 'android' -> 'emulator' ->> 'state' = 'read'
        AND inventory.mobile_tools -> 'android' -> 'sdkPackages' ->> 'state' = 'read'
        AND (inventory.mobile_tools -> 'android' -> 'sdkPackages' -> 'entries') @> jsonb_build_array(
          jsonb_build_object('path', parameters -> 'spec' -> 'image')
        )
    )";

pub(in crate::work::jobs) async fn next(
    conn: &mut PgConnection,
    (account, node, system): (OperatorId, DeviceId, WorkOs),
    (types, now): (&[&str], DateTime<Utc>),
) -> Result<Option<Job>, Error> {
    let sql = format!(
        "{SELECT_JOB}WHERE state = 'queued' AND work_type = ANY($3) AND created_at > $4
         AND (machine_id IS NULL OR machine_id = $2)
         AND EXISTS (
           SELECT 1 FROM jobs.device_work binding WHERE binding.job_id = jobs.jobs.id
             AND binding.account_id = $1 AND binding.work_type = jobs.jobs.work_type
         )
         AND (work_type = 'device_reclaim' OR EXISTS (
           SELECT 1 FROM metrics.inventories inventory WHERE inventory.device_id = $2
             AND inventory.found_at > $5 AND inventory.os = $6
             AND ({APPLE_PLACEMENT} OR {ANDROID_PLACEMENT})
         ))
         ORDER BY (work_type = 'device_reclaim') DESC, created_at, id
         LIMIT 1 FOR UPDATE SKIP LOCKED"
    );
    let row: Option<JobRow> = sqlx::query_as(&sql)
        .bind(account)
        .bind(node)
        .bind(types)
        .bind(now - WAIT)
        .bind(now - INVENTORY_AGE)
        .bind(system.as_str())
        .bind(now)
        .fetch_optional(conn)
        .await?;
    row.map(Job::try_from).transpose()
}

#[derive(sqlx::FromRow)]
pub(in crate::work::jobs) struct Receipt {
    lease_id: Uuid,
    generation: i32,
    work_type: String,
    pub report: Option<Json<Recorded>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(in crate::work::jobs) struct Recorded {
    pub state: WorkState,
    pub device: DeviceReport,
}

impl Receipt {
    pub(in crate::work::jobs) fn matches(&self, scope: DeviceScope, kind: WorkType) -> bool {
        self.lease_id == scope.lease
            && self.generation == i32::from(scope.generation)
            && self.work_type == kind.as_str()
    }
}

pub(in crate::work::jobs) async fn receipt(
    conn: &mut PgConnection,
    job: JobId,
    account: OperatorId,
) -> Result<Option<Receipt>, Error> {
    Ok(sqlx::query_as(
        "SELECT lease_id, generation, work_type, report FROM jobs.device_work
         WHERE job_id = $1 AND account_id = $2",
    )
    .bind(job)
    .bind(account)
    .fetch_optional(conn)
    .await?)
}

pub(in crate::work::jobs) async fn save_report(
    conn: &mut PgConnection,
    job: JobId,
    account: OperatorId,
    report: &Recorded,
) -> Result<(), Error> {
    let scope = report.device.scope();
    let updated = sqlx::query(
        "UPDATE jobs.device_work SET report = $3
         WHERE job_id = $1 AND account_id = $2 AND lease_id = $4 AND generation = $5",
    )
    .bind(job)
    .bind(account)
    .bind(Json(report))
    .bind(scope.lease)
    .bind(i32::from(scope.generation))
    .execute(conn)
    .await?;
    if updated.rows_affected() != 1 {
        return Err(Error::Unreadable);
    }
    Ok(())
}

pub(in crate::work::jobs) async fn expired(
    conn: &mut PgConnection,
    now: DateTime<Utc>,
) -> Result<Vec<(OperatorId, JobId)>, Error> {
    Ok(sqlx::query_as(
        "SELECT binding.account_id, job.id FROM jobs.device_work binding
         JOIN jobs.jobs job ON job.id = binding.job_id
         WHERE (job.state = 'queued' AND job.created_at <= $1)
            OR (job.lease_ends_at IS NOT NULL AND
               (job.lease_ends_at <= $2 OR job.claimed_at + make_interval(secs => job.limit_seconds) <= $2))
         ORDER BY binding.account_id, job.id LIMIT 50",
    )
    .bind(now - WAIT)
    .bind(now)
    .fetch_all(conn)
    .await?)
}

pub(in crate::work::jobs) fn timed_out(job: &Job, now: DateTime<Utc>) -> bool {
    if job.state == crate::work::jobs::State::Queued {
        job.created_at <= now - WAIT
    } else {
        job.lease_ends_at.is_some_and(|until| until <= now)
            || job.claimed_at.is_some_and(|since| {
                job.state.is_held()
                    && i64::try_from(job.asked.limits.seconds)
                        .is_ok_and(|seconds| (now - since).num_seconds() >= seconds)
            })
    }
}
