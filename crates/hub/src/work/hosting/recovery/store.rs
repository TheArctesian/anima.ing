//! Storage for H77. Scope and filters apply before the ordered limit.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::ids::{DeviceId, JobId};

use super::{Scope, Selection, cursor::Position};

const WINDOW: TimeDelta = TimeDelta::days(30);

#[derive(FromRow)]
pub(super) struct Row {
    pub(super) operation_id: JobId,
    pub(super) request_id: Option<Uuid>,
    pub(super) application_id: String,
    pub(super) device_id: DeviceId,
    pub(super) queued_at: DateTime<Utc>,
    pub(super) state: String,
    pub(super) health: Option<String>,
}

impl Row {
    pub(super) const fn position(&self) -> Position {
        Position {
            queued_at: self.queued_at,
            job: self.operation_id,
        }
    }
}

const PAGE: &str = "select job.id AS operation_id, handoff.id AS request_id,
            job.parameters->>'application' AS application_id, job.machine_id AS device_id,
            job.created_at AS queued_at, job.state, job.result->>'health' AS health
         from jobs.jobs job
         left join lateral (
             select request.id from hosting.requests request
             join access.api_tokens token on token.id = request.requester_id
             where request.queued_job_id = job.id and request.action = 'catalogue_install'
                 and request.operator_id = $1 and request.approved_at is not null
                 and ($2 or request.requester_id = $3)
                 and token.operator_id = request.operator_id and token.scope = 'write'
                 and (token.expires_at is null or token.expires_at > $4)
                 and (token.idle_seconds is null
                      or token.last_used_at + token.idle_seconds * interval '1 second' > $4)
                 and (token.kind in ('login', 'command_line')
                      or (token.kind = 'api_key' and 'HOSTING_REQUEST' = any(token.permissions)))
                 and request.application_id::text = job.parameters->>'application'
                 and request.intent->>'deviceId' = job.machine_id::text
         ) handoff on $5
         where job.kind = 'host' and job.work_type = 'application_apply'
             and job.machine_id is not null and job.parameters->>'application' is not null
             and job.created_at <= $6 and (job.ended_at is null or job.ended_at >= $7)
             and ($8::uuid is null or job.machine_id = $8)
             and ($9::text is null or job.parameters->>'application' = $9)
             and ($10::text is null or job.state = $10)
             and ($11::timestamptz is null or (job.created_at, job.id) < ($11, $12))
             and (handoff.id is not null or (
                 $13
                 and not exists (select 1 from hosting.requests r where r.queued_job_id = job.id)
                 and not exists (
                     select 1 from events.audit_log a
                     where a.at = job.created_at and a.target_type = 'job' and a.target_id = job.id::text
                         and a.action = 'accept' and a.change ? 'hostingRequestId'
                 )
                 and exists (
                     select 1 from events.audit_log a
                     where a.at = job.created_at and a.target_type = 'job' and a.target_id = job.id::text
                         and a.action = 'create' and a.operator_id = $1 and a.actor_kind = 'user'
                         and a.token_kind in ('login', 'browser')
                 )
             ))
         order by job.created_at desc, job.id desc limit $14";

pub(super) async fn page(
    db: &PgPool,
    (scope, input): (&Scope, &Selection),
    (first_read, now): (DateTime<Utc>, DateTime<Utc>),
    after: Option<Position>,
) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(PAGE)
        .bind(scope.operator)
        .bind(scope.browser)
        .bind(scope.requester)
        .bind(now)
        .bind(input.handoff())
        .bind(first_read)
        .bind(first_read - WINDOW)
        .bind(input.device)
        .bind(input.application.map(|id| id.to_string()))
        .bind(input.state)
        .bind(after.map(|position| position.queued_at))
        .bind(after.map(|position| position.job))
        .bind(input.direct(scope))
        .bind(input.limit + 1)
        .fetch_all(db)
        .await
}
