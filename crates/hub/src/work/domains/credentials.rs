//! Shared, ordered token locks for domain connection and ingress confirmation.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection};

use crate::ids::TokenId;

use super::store::Principal;

const TOKEN_FIELDS: &str =
    "select id, kind, scope, expires_at, idle_seconds, last_used_at, permissions
                           from access.api_tokens";

#[derive(FromRow)]
pub(super) struct Token {
    id: TokenId,
    kind: String,
    scope: String,
    expires_at: Option<DateTime<Utc>>,
    idle_seconds: Option<i32>,
    last_used_at: Option<DateTime<Utc>>,
    permissions: Vec<String>,
}

impl Token {
    pub(super) fn reviews(&self, reviewer: TokenId, now: DateTime<Utc>) -> bool {
        self.id == reviewer && self.kind == "browser" && self.active_at(now)
    }

    pub(super) fn represents(&self, requester: Option<TokenId>, now: DateTime<Utc>) -> bool {
        Some(self.id) == requester && self.can_request(now)
    }

    fn active_at(&self, now: DateTime<Utc>) -> bool {
        self.scope == "write"
            && self.expires_at.is_none_or(|expiry| expiry > now)
            && self.idle_seconds.is_none_or(|seconds| {
                self.last_used_at
                    .is_some_and(|last| now - last < TimeDelta::seconds(i64::from(seconds)))
            })
    }

    fn can_request(&self, now: DateTime<Utc>) -> bool {
        self.active_at(now)
            && match self.kind.as_str() {
                "login" | "browser" | "command_line" => true,
                "api_key" => self
                    .permissions
                    .iter()
                    .any(|permission| permission == "HOSTING_DOMAIN_REQUEST"),
                _ => false,
            }
    }
}

pub(super) async fn lock(
    db: &mut PgConnection,
    who: Principal,
    requester: Option<TokenId>,
) -> Result<Vec<Token>, sqlx::Error> {
    // Token deletion clears the draft's foreign key, so both operations lock tokens before
    // the request. Sorting also orders the locks when a browser reviews its own request.
    let statement = format!(
        "{TOKEN_FIELDS} where operator_id = $1 and (id = $2 or id = $3) order by id for share"
    );
    sqlx::query_as::<_, Token>(&statement)
        .bind(who.operator)
        .bind(who.requester)
        .bind(requester)
        .fetch_all(db)
        .await
}

/// Read a current credential within the preview's coherent read-only snapshot.
pub(super) async fn observed(
    db: &mut PgConnection,
    who: Principal,
) -> Result<Option<Token>, sqlx::Error> {
    let statement = format!("{TOKEN_FIELDS} where operator_id = $1 and id = $2");
    sqlx::query_as(&statement)
        .bind(who.operator)
        .bind(who.requester)
        .fetch_optional(db)
        .await
}
