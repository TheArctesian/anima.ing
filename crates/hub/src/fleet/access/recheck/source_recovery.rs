//! A2r checks the caller and its sign-in parent in the source submission snapshot.
use crate::fleet::access::{Identity, TokenKind};
use chrono::{DateTime, Utc};
use sqlx::PgConnection;

pub(crate) async fn current(
    conn: &mut PgConnection,
    identity: &Identity,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let Some(operator) = identity.operator() else {
        return Ok(false);
    };
    if identity.kind() == TokenKind::CommandLine && !identity.linked_command_line() {
        return Ok(false);
    }
    sqlx::query_scalar(
        "WITH valid AS (
           SELECT token.id, token.kind, token.parent_id
           FROM access.api_tokens token JOIN access.operators owner ON owner.id=token.operator_id
           WHERE owner.id=$2 AND token.scope='write'
           AND (token.expires_at IS NULL OR token.expires_at > $3)
           AND (token.idle_seconds IS NULL OR
                token.last_used_at + token.idle_seconds * interval '1 second' > $3)
         )
         SELECT EXISTS (SELECT FROM valid child
           WHERE child.id=$1 AND child.kind=$4 AND (
             (child.kind IN ('login','browser') AND child.parent_id IS NULL)
             OR (child.kind='command_line' AND EXISTS (
                 SELECT FROM valid parent WHERE parent.id=child.parent_id
                 AND parent.parent_id IS NULL AND parent.kind IN ('login','browser')
             ))
           )
         )",
    )
    .bind(identity.token())
    .bind(operator.id)
    .bind(now)
    .bind(identity.kind().as_str())
    .fetch_one(conn)
    .await
}

/// A2t only. Preserve the original link and all deadlines across independent read snapshots.
#[cfg(test)]
impl Identity {
    pub(crate) async fn staging_session(
        &self,
        conn: &mut PgConnection,
        now: DateTime<Utc>,
    ) -> Result<Option<(Option<crate::ids::TokenId>, Option<DateTime<Utc>>)>, sqlx::Error> {
        if !current(conn, self, now).await? {
            return Ok(None);
        }
        sqlx::query_as(
            "SELECT child.parent_id, least(child.expires_at, parent.expires_at,
                     child.last_used_at + child.idle_seconds * interval '1 second',
                     parent.last_used_at + parent.idle_seconds * interval '1 second', $2::timestamptz)
               FROM access.api_tokens child LEFT JOIN access.api_tokens parent ON parent.id=child.parent_id
              WHERE child.id=$1",
        )
        .bind(self.token())
        .bind(self.expires_at())
        .fetch_optional(conn)
        .await
    }
}
