//! H92's exact live operator credential, including the original linked parent.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use crate::ids::{OperatorId, TokenId};

#[derive(sqlx::FromRow)]
struct Grant {
    kind: String,
    parent_id: Option<TokenId>,
    deadline: Option<DateTime<Utc>>,
}

pub(crate) struct FollowSession {
    pub(crate) parent: Option<TokenId>,
    pub(crate) deadline: Option<DateTime<Utc>>,
}

async fn lock(
    conn: &mut PgConnection,
    (token, owner): (TokenId, OperatorId),
    now: DateTime<Utc>,
) -> Result<Option<Grant>, sqlx::Error> {
    sqlx::query_as(
        "SELECT token.kind, token.parent_id,
                    least(token.expires_at, token.last_used_at
                          + token.idle_seconds * interval '1 second') AS deadline
           FROM access.api_tokens token JOIN access.operators owner ON owner.id = token.operator_id
          WHERE token.id = $1 AND owner.id = $2 AND token.scope = 'write'
            AND token.kind IN ('login', 'browser', 'command_line')
            AND (token.expires_at IS NULL OR token.expires_at > $3)
            AND (token.idle_seconds IS NULL OR
                 token.last_used_at + token.idle_seconds * interval '1 second' > $3)
            FOR SHARE OF token",
    )
    .bind(token)
    .bind(owner)
    .bind(now)
    .fetch_optional(conn)
    .await
}

/// The caller can compare the returned parent to the frozen owner proof of an existing receipt.
pub(crate) async fn current(
    conn: &mut PgConnection,
    (token, owner): (TokenId, OperatorId),
    now: DateTime<Utc>,
) -> Result<Option<FollowSession>, sqlx::Error> {
    let Some((kind, parent)) = sqlx::query_as::<_, (String, Option<TokenId>)>(
        "SELECT kind, parent_id FROM access.api_tokens WHERE id = $1 AND operator_id = $2",
    )
    .bind(token)
    .bind(owner)
    .fetch_optional(&mut *conn)
    .await?
    else {
        return Ok(None);
    };
    // Session deletion and reparenting hold the parent before they change its linked child.
    let parent_deadline = match (kind.as_str(), parent) {
        ("login" | "browser", None) => None,
        ("command_line", Some(parent)) => {
            let Some(grant) = lock(conn, (parent, owner), now).await? else {
                return Ok(None);
            };
            if !matches!(grant.kind.as_str(), "login" | "browser") || grant.parent_id.is_some() {
                return Ok(None);
            }
            grant.deadline
        }
        _ => return Ok(None),
    };
    let Some(child) = lock(conn, (token, owner), now).await? else {
        return Ok(None);
    };
    if child.kind != kind || child.parent_id != parent {
        return Ok(None);
    }
    let deadline = child.deadline.into_iter().chain(parent_deadline).min();
    Ok(Some(FollowSession { parent, deadline }))
}
