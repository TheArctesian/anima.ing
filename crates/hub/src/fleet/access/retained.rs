#![cfg(all(unix, debug_assertions, feature = "disposable-a2s"))]
//! A2s. Observe the exact sign-in and its parent in the Projects read snapshot.
use super::{Identity, TokenKind, source_recovery_session};
use crate::{
    fleet::events::{ActorKind, ClientAddr},
    ids::OperatorId,
};
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

#[derive(PartialEq, Eq)]
pub(crate) struct Session {
    pub operator: OperatorId,
    credential: Uuid,
    parent: Option<Uuid>,
    pub expires: Option<DateTime<Utc>>,
}

pub(crate) async fn session(
    conn: &mut PgConnection,
    identity: &Identity,
    client: ClientAddr,
    now: DateTime<Utc>,
) -> Result<Option<Session>, sqlx::Error> {
    let Some(operator) = identity
        .operator()
        .filter(|op| op.actor.kind() == ActorKind::User)
    else {
        return Ok(None);
    };
    if !matches!(identity.kind(), TokenKind::Login | TokenKind::CommandLine)
        || !source_recovery_session(conn, identity, now).await?
    {
        return Ok(None);
    }
    // The ordinary edge check is cached. Also require a fresh network match at both reads.
    let binding: Option<(Option<Uuid>,Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT child.parent_id, LEAST(child.expires_at, parent.expires_at,
            child.last_used_at + child.idle_seconds * interval '1 second',
            parent.last_used_at + parent.idle_seconds * interval '1 second', $3::timestamptz)
         FROM access.api_tokens child LEFT JOIN access.api_tokens parent ON parent.id=child.parent_id
         WHERE child.id=$1
         AND EXISTS (SELECT FROM access.permitted_networks WHERE $2::text::inet <<= cidr)",
    )
    .bind(identity.token())
    .bind(client.0.to_string())
    .bind(identity.expires_at())
    .fetch_optional(conn)
    .await?;
    Ok(binding.map(|(parent, expires)| Session {
        expires,
        operator: operator.id,
        credential: identity.token(),
        parent,
    }))
}
