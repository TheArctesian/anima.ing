use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::Request;
use crate::ids::{JobId, OperatorId, TokenId};

pub(in crate::work::hosting::catalogue_overrides) struct Locked {
    pub request: Request,
    pub requester_expires: Option<DateTime<Utc>>,
}

pub(in crate::work::hosting::catalogue_overrides) async fn lock_requester(
    conn: &mut PgConnection,
    operator: OperatorId,
    requester: TokenId,
) -> Result<Option<Option<DateTime<Utc>>>, sqlx::Error> {
    sqlx::query_scalar(
        "select least(t.expires_at, t.last_used_at + t.idle_seconds * interval '1 second')
         from access.api_tokens t
         where t.id = $1 and t.operator_id = $2 and t.scope = 'write'
           and (t.idle_seconds is null or t.last_used_at is not null)
           and ((t.kind = 'api_key' and 'CATALOGUE_OVERRIDE_REQUEST' = any(t.permissions))
                or t.kind in ('login', 'command_line', 'browser'))
         for share",
    )
    .bind(requester)
    .bind(operator)
    .fetch_optional(conn)
    .await
}

pub(in crate::work::hosting::catalogue_overrides) async fn lock(
    conn: &mut PgConnection,
    operator: OperatorId,
    reviewer: TokenId,
    id: Uuid,
) -> Result<Option<Locked>, sqlx::Error> {
    let requester: Option<TokenId> = sqlx::query_scalar(
        "select requester_id from hosting.catalogue_override_requests where id = $1 and operator_id = $2",
    )
    .bind(id)
    .bind(operator)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(requester) = requester.filter(|requester| *requester != reviewer) else {
        return Ok(None);
    };
    let Some(requester_expires) = lock_requester(conn, operator, requester).await? else {
        return Ok(None);
    };
    let request: Option<Request> = sqlx::query_as(
        "select id, revision, expires_at, application_id, proposal_digest, intent, projection,
                queued_job_id, approved_by
         from hosting.catalogue_override_requests
         where id = $1 and operator_id = $2 and requester_id = $3 for update",
    )
    .bind(id)
    .bind(operator)
    .bind(requester)
    .fetch_optional(conn)
    .await?;
    Ok(request.map(|request| Locked {
        request,
        requester_expires,
    }))
}

pub(in crate::work::hosting::catalogue_overrides) async fn bind_apply(
    conn: &mut PgConnection,
    request: Uuid,
    (probe, apply): (JobId, JobId),
    (reviewer, now, approved_until): (TokenId, DateTime<Utc>, DateTime<Utc>),
) -> Result<Request, sqlx::Error> {
    sqlx::query(
        "update hosting.catalogue_override_checks set consumed_at = $1
         where request_id = $2 and job_id = $3 and consumed_at is null and valid_until > $1
         returning job_id",
    )
    .bind(now)
    .bind(request)
    .bind(probe)
    .fetch_one(&mut *conn)
    .await?;
    sqlx::query_as(
        "update hosting.catalogue_override_requests
          set queued_job_id = $1, approved_at = $2, approved_by = $3, approved_until = $4
         where id = $5 and queued_job_id is null
         returning id, revision, expires_at, application_id, proposal_digest, intent, projection,
                   queued_job_id, approved_by",
    )
    .bind(apply)
    .bind(now)
    .bind(reviewer)
    .bind(approved_until)
    .bind(request)
    .fetch_one(conn)
    .await
}
