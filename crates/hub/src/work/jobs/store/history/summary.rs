//! The exact live key, grant and installed generation, read in the caller's snapshot.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::ids::{DeviceId, JobId, OperatorId, TokenId};

#[derive(Clone, Copy)]
pub(in crate::work::jobs) struct Subject {
    pub token: TokenId,
    pub owner: OperatorId,
    pub application: Uuid,
    pub device: DeviceId,
}

#[derive(FromRow)]
pub(in crate::work::jobs) struct Grant {
    pub id: Uuid,
    pub generation: Uuid,
    pub history_ordinal: i64,
    pub expires_at: DateTime<Utc>,
    pub token_expires_at: Option<DateTime<Utc>>,
}

impl Grant {
    pub(in crate::work::jobs) fn expires(&self) -> DateTime<Utc> {
        self.token_expires_at
            .map_or(self.expires_at, |at| at.min(self.expires_at))
    }
}

#[derive(FromRow)]
pub(in crate::work::jobs) struct SummaryRow {
    pub job_id: JobId,
    pub kind: String,
    pub state: String,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

pub(in crate::work::jobs) async fn grant(
    conn: &mut PgConnection,
    subject: Subject,
    now: DateTime<Utc>,
) -> Result<Option<Grant>, sqlx::Error> {
    sqlx::query_as(
        "SELECT grant_row.id, grant_row.generation, grant_row.expires_at, binding.history_ordinal,
                least(token.expires_at, token.last_used_at + token.idle_seconds * interval '1 second')
                    AS token_expires_at
         FROM jobs.application_history_grants AS grant_row
         JOIN access.api_tokens AS token ON token.id = grant_row.credential_id
           AND token.operator_id = grant_row.operator_id AND token.scope = 'write'
           AND token.kind = 'api_key' AND token.made_for = 'agent'
           AND 'APPLICATION_HISTORY' = ANY(token.permissions)
           AND (token.expires_at IS NULL OR token.expires_at > $5)
           AND (token.idle_seconds IS NULL OR
                token.last_used_at + token.idle_seconds * interval '1 second' > $5)
         JOIN access.operators AS owner ON owner.id = grant_row.operator_id
         JOIN devices.devices AS device ON device.id = grant_row.device_id
         JOIN jobs.application_machines AS binding ON binding.application_id = grant_row.application_id
           AND binding.device_id = grant_row.device_id AND binding.history_generation = grant_row.generation
           AND binding.history_installed
         WHERE grant_row.credential_id = $1 AND grant_row.operator_id = $2
           AND grant_row.application_id = $3 AND grant_row.device_id = $4 AND grant_row.expires_at > $5",
    )
    .bind(subject.token)
    .bind(subject.owner)
    .bind(subject.application)
    .bind(subject.device)
    .bind(now)
    .fetch_optional(conn)
    .await
}

pub(in crate::work::jobs) async fn rows(
    conn: &mut PgConnection,
    (subject, generation): (Subject, Uuid),
    include_back: bool,
    (limit, high_water, after): (i64, i64, Option<(DateTime<Utc>, JobId)>),
) -> Result<Vec<SummaryRow>, sqlx::Error> {
    let (at, id) = after.unzip();
    sqlx::query_as(
        "SELECT work.job_id, work.kind, job.state, job.reason, job.created_at, job.ended_at
         FROM jobs.application_history_work AS work JOIN jobs.jobs AS job ON job.id = work.job_id
         WHERE work.application_id = $1 AND work.device_id = $2 AND work.generation = $3
           AND work.ordinal <= $4 AND work.kind IS NOT NULL
           AND ($8 OR work.kind <> 'back')
           AND ($5::timestamptz IS NULL OR (job.created_at, job.id) < ($5, $6))
         ORDER BY job.created_at DESC, job.id DESC LIMIT $7",
    )
    .bind(subject.application)
    .bind(subject.device)
    .bind(generation)
    .bind(high_water)
    .bind(at)
    .bind(id)
    .bind(limit)
    .bind(include_back)
    .fetch_all(conn)
    .await
}
