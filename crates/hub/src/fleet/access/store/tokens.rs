//! The SQL for `access.api_tokens`: login, browser, API-key and builder tokens, stored only as
//! their hash (D-7, D-23, BLD-023).

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{FromRow, PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{
    fleet::access::{
        login::browser_ticket::TicketHash,
        tokens::{Scope, TokenHash, TokenKind},
    },
    ids::OperatorId,
};

/// Deletes every token of the operator.
pub(in crate::fleet::access) async fn delete_operator_tokens(
    conn: &mut PgConnection,
    operator: OperatorId,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from access.api_tokens where operator_id = $1")
        .bind(operator)
        .execute(conn)
        .await?;
    Ok(())
}

/// A login, browser or builder token row to insert; none has a name or a display prefix.
pub(in crate::fleet::access) struct NewToken {
    pub operator: OperatorId,
    pub hash: TokenHash,
    pub kind: TokenKind,
    pub scope: Scope,
    pub expires_at: DateTime<Utc>,
}

/// Inserts the token and returns its id.
pub(in crate::fleet::access) async fn insert_token(
    conn: &mut PgConnection,
    token: &NewToken,
    now: DateTime<Utc>,
) -> Result<Uuid, sqlx::Error> {
    insert_token_with_idle(conn, token, now, None).await
}

/// Inserts the token with the longest time with no request before it is refused, and returns
/// its id. Only the browser session of a hosted hub has such a rule (HMD-062). A token with a
/// rule counts as used at `now`, so that the time with no request starts when it is made.
pub(in crate::fleet::access) async fn insert_token_with_idle(
    conn: &mut PgConnection,
    token: &NewToken,
    now: DateTime<Utc>,
    idle: Option<TimeDelta>,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::now_v7();
    sqlx::query(
        "insert into access.api_tokens \
         (id, operator_id, token_hash, kind, scope, expires_at, created_at, idle_seconds, \
         last_used_at) values ($1, $2, $3, $4, $5, $6, $7, $8, case when $8 is null then null \
         else $7 end)",
    )
    .bind(id)
    .bind(token.operator)
    .bind(&token.hash.0[..])
    .bind(token.kind.as_str())
    .bind(token.scope.as_str())
    .bind(token.expires_at)
    .bind(now)
    .bind(idle.and_then(|idle| i32::try_from(idle.num_seconds()).ok()))
    .execute(conn)
    .await?;
    Ok(id)
}

/// A stored token with its operator's name.
#[derive(FromRow)]
pub(in crate::fleet::access) struct StoredToken {
    pub id: Uuid,
    pub operator_id: OperatorId,
    pub username: String,
    pub kind: String,
    pub has_parent: bool,
    pub scope: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    /// The seconds with no request after which the token is refused; `None` for no such rule.
    pub idle_seconds: Option<i32>,
    /// An API key's name and what it is made for; `None` for the other kinds (LOG-015).
    pub name: Option<String>,
    pub made_for: Option<String>,
    /// The permissions of an API key, as stored; empty for the other kinds (R-335).
    pub permissions: Vec<String>,
}

pub(in crate::fleet::access) async fn token_by_hash(
    db: impl PgExecutor<'_>,
    hash: TokenHash,
) -> Result<Option<StoredToken>, sqlx::Error> {
    sqlx::query_as(
        "select t.id, t.operator_id, o.username, t.kind, t.parent_id is not null as has_parent, t.scope, t.expires_at, t.last_used_at, \
         t.idle_seconds, t.name, t.made_for, t.permissions from access.api_tokens t join access.operators o on o.id = t.operator_id \
         where t.token_hash = $1",
    )
    .bind(&hash.0[..])
    .fetch_optional(db)
    .await
}

pub(in crate::fleet::access) async fn touch_token(
    db: impl PgExecutor<'_>,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query("update access.api_tokens set last_used_at = $2 where id = $1")
        .bind(id)
        .bind(now)
        .execute(db)
        .await?;
    Ok(())
}

/// A token that an open connection still holds.
#[derive(FromRow)]
pub(in crate::fleet::access) struct Open {
    /// Whether it ends after a time with no use (HMD-062).
    pub idles: bool,
}

/// The token while it is stored and, with an idle rule, used in that time before `now`:
/// `logout`, `operator set` and `prune` delete tokens.
pub(in crate::fleet::access) async fn open_token(
    db: impl PgExecutor<'_>,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<Open>, sqlx::Error> {
    sqlx::query_as(
        "select idle_seconds is not null as idles from access.api_tokens where id = $1 and \
         (idle_seconds is null or last_used_at + idle_seconds * interval '1 second' > $2)",
    )
    .bind(id)
    .bind(now)
    .fetch_optional(db)
    .await
}

/// Keeps the hash of the spent browser ticket that the token was given for (HMD-062).
pub(in crate::fleet::access) async fn keep_browser_ticket(
    conn: &mut PgConnection,
    id: Uuid,
    ticket: TicketHash,
) -> Result<(), sqlx::Error> {
    sqlx::query("update access.api_tokens set browser_ticket_hash = $2 where id = $1")
        .bind(id)
        .bind(&ticket.0[..])
        .execute(conn)
        .await?;
    Ok(())
}

/// Deletes the token that was given for the ticket, and returns its operator; `None` when there
/// is no such token any more.
pub(in crate::fleet::access) async fn delete_token_of_ticket(
    conn: &mut PgConnection,
    ticket: TicketHash,
) -> Result<Option<(OperatorId, String)>, sqlx::Error> {
    sqlx::query_as(
        "delete from access.api_tokens t using access.operators o \
         where t.browser_ticket_hash = $1 and o.id = t.operator_id returning o.id, o.username",
    )
    .bind(&ticket.0[..])
    .fetch_optional(conn)
    .await
}

/// Deletes the token. Returns false if it was already gone.
pub(in crate::fleet::access) async fn delete_token(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query("delete from access.api_tokens where id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(done.rows_affected() == 1)
}

/// Deletes the token if it is a builder token, so no other token is revoked through a builder.
/// Returns false if there was no such builder token.
pub(in crate::fleet::access) async fn delete_builder_token(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done =
        sqlx::query("delete from access.api_tokens where id = $1 and kind = $2 and scope = $3")
            .bind(id)
            .bind(TokenKind::Builder.as_str())
            .bind(Scope::Builder.as_str())
            .execute(conn)
            .await?;
    Ok(done.rows_affected() == 1)
}

/// Whether the token is there still, and then locked for this transaction. A request that began
/// before the token was deleted holds its identity still.
pub(in crate::fleet::access) async fn hold_token(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let found: Option<Uuid> =
        sqlx::query_scalar("select id from access.api_tokens where id = $1 for update")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    Ok(found.is_some())
}

/// When the token last passed a TOTP code, or `None` (VLT-005). Locks the row, so two reveals
/// of one token check and count their codes one after the other.
pub(in crate::fleet::access) async fn lock_token_totp(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    let found: Option<Option<DateTime<Utc>>> =
        sqlx::query_scalar("select totp_at from access.api_tokens where id = $1 for update")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    Ok(found.flatten())
}

/// Records that the token passed a TOTP code at `at`, and clears its count of wrong codes.
pub(in crate::fleet::access) async fn pass_token_totp(
    conn: &mut PgConnection,
    id: Uuid,
    at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query("update access.api_tokens set totp_at = $2, totp_failures = 0 where id = $1")
        .bind(id)
        .bind(at)
        .execute(conn)
        .await?;
    Ok(())
}

/// Counts one wrong TOTP code of the token, and returns the count since it last passed one, or
/// `None` when the token is gone.
pub(in crate::fleet::access) async fn fail_token_totp(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<i16>, sqlx::Error> {
    sqlx::query_scalar(
        "update access.api_tokens set totp_failures = totp_failures + 1 where id = $1 \
         returning totp_failures",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}
