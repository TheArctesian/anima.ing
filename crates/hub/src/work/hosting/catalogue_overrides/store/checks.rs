use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::ADMISSION_QUEUE_SECONDS;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::Request;
use crate::ids::JobId;

const MIN_GAP: TimeDelta = TimeDelta::seconds(10);

#[derive(FromRow)]
pub(in crate::work::hosting::catalogue_overrides) struct Check {
    pub job_id: JobId,
    pub sequence: i16,
    pub admission_id: Option<Uuid>,
    pub accepted_at: Option<DateTime<Utc>>,
    pub valid_until: Option<DateTime<Utc>>,
    pub enqueued_at: DateTime<Utc>,
    pub state: Option<String>,
    pub ended_at: Option<DateTime<Utc>>,
    pub lease_until: Option<DateTime<Utc>>,
    pub reason: Option<String>,
}

impl Check {
    pub(in crate::work::hosting::catalogue_overrides) fn outstanding(
        &self,
        now: DateTime<Utc>,
    ) -> bool {
        match self.state.as_deref() {
            Some("queued") => queue_deadline(self.enqueued_at) > now,
            Some("claimed" | "preparing" | "running" | "finishing") => {
                self.lease_until.is_some_and(|until| now < until)
            }
            _ => false,
        }
    }

    fn settled(&self) -> DateTime<Utc> {
        self.ended_at
            .or(self.lease_until)
            .unwrap_or_else(|| queue_deadline(self.enqueued_at))
    }
}

fn queue_deadline(now: DateTime<Utc>) -> DateTime<Utc> {
    now + TimeDelta::seconds(i64::try_from(ADMISSION_QUEUE_SECONDS).expect("small K10 interval"))
}

pub(in crate::work::hosting::catalogue_overrides) async fn latest(
    db: &PgPool,
    id: Uuid,
) -> Result<Option<Check>, sqlx::Error> {
    sqlx::query_as(SELECT_LATEST)
        .bind(id)
        .fetch_optional(db)
        .await
}

const SELECT_LATEST: &str =
    "select c.job_id, c.sequence, c.admission_id, c.accepted_at, c.valid_until, c.enqueued_at,
            j.state, j.ended_at, j.lease_ends_at as lease_until, j.reason
     from hosting.catalogue_override_checks c
     left join jobs.jobs j on j.id = c.job_id and j.work_type = 'application_admission'
       and j.machine_id = c.device_id
     where c.request_id = $1
     order by c.sequence desc limit 1";

pub(in crate::work::hosting::catalogue_overrides) async fn passing(
    conn: &mut PgConnection,
    request: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<Check>, sqlx::Error> {
    let sql = format!("{SELECT_LATEST} for update of c");
    let found: Option<Check> = sqlx::query_as(&sql)
        .bind(request)
        .fetch_optional(conn)
        .await?;
    Ok(found.filter(|check| {
        check.admission_id.is_some()
            && check.state.as_deref() == Some("done")
            && check.valid_until.is_some_and(|until| now < until)
    }))
}

pub(in crate::work::hosting::catalogue_overrides) enum Enqueue {
    Existing,
    Throttled,
    Next(i16),
}

pub(in crate::work::hosting::catalogue_overrides) async fn limit(
    conn: &mut PgConnection,
    request: &Request,
    now: DateTime<Utc>,
) -> Result<Enqueue, sqlx::Error> {
    let latest: Option<Check> = sqlx::query_as(SELECT_LATEST)
        .bind(request.id)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(latest) = &latest {
        if latest.outstanding(now) {
            return Ok(Enqueue::Existing);
        }
        if latest.sequence >= 3 || latest.settled() + MIN_GAP > now {
            return Ok(Enqueue::Throttled);
        }
    }
    let active: bool = sqlx::query_scalar(
        "select exists (
             select 1 from hosting.catalogue_override_checks c
             join jobs.jobs j on j.id = c.job_id
             where c.device_id = $1 and
               ((j.state = 'queued' and c.enqueued_at > $2)
                or (j.state in ('claimed', 'preparing', 'running', 'finishing') and j.lease_ends_at > $3))
         )",
    )
    .bind(request.intent.device_id)
    .bind(now - TimeDelta::seconds(20))
    .bind(now)
    .fetch_one(&mut *conn)
    .await?;
    let recent: i64 = sqlx::query_scalar(
        "select count(*) from hosting.catalogue_override_checks where enqueued_at > $1",
    )
    .bind(now - TimeDelta::minutes(1))
    .fetch_one(conn)
    .await?;
    if active || recent >= 10 {
        return Ok(Enqueue::Throttled);
    }
    Ok(Enqueue::Next(latest.map_or(1, |check| check.sequence + 1)))
}

pub(in crate::work::hosting::catalogue_overrides) async fn add(
    conn: &mut PgConnection,
    request: &Request,
    (sequence, job): (i16, JobId),
    (now, deadline): (DateTime<Utc>, DateTime<Utc>),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into hosting.catalogue_override_checks
            (request_id, job_id, device_id, sequence, enqueued_at, enqueued_until)
         values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(request.id)
    .bind(job)
    .bind(request.intent.device_id)
    .bind(sequence)
    .bind(now)
    .bind(deadline)
    .execute(conn)
    .await?;
    Ok(())
}
