//! The reads of the trigger history `bots.triggers` (THR-277, THR-280), and the trigger of a run by
//! hand (`runBot`, TH193).

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::super::model::{Reason, Trigger, TriggerKind, TriggerOutcome};
use super::super::{Error, TriggerQuery};
use crate::ids::{BotId, BotTriggerId};

#[derive(FromRow)]
struct TriggerRow {
    id: Uuid,
    bot_id: BotId,
    kind: String,
    reference: String,
    repository_id: Option<Uuid>,
    author: Option<i64>,
    author_login: Option<String>,
    at: DateTime<Utc>,
    outcome: String,
    reason: Option<String>,
    thread: Option<Uuid>,
}

impl TriggerRow {
    fn into_trigger(self) -> Result<Trigger, Error> {
        Ok(Trigger {
            id: self.id.into(),
            bot: self.bot_id,
            kind: TriggerKind::parse(&self.kind).ok_or(Error::Unreadable)?,
            reference: self.reference,
            repository: self.repository_id.map(Into::into),
            author: self.author,
            author_login: self.author_login,
            at: self.at,
            outcome: TriggerOutcome::parse(&self.outcome).ok_or(Error::Unreadable)?,
            reason: (self.reason.as_deref())
                .map(|reason| Reason::parse(reason).ok_or(Error::Unreadable))
                .transpose()?,
            thread: self.thread,
        })
    }
}

const COLUMNS: &str = "SELECT id, bot_id, kind, reference, repository_id, author, author_login, at, \
     outcome, reason, thread FROM bots.triggers";

/// The trigger that the run by hand `request` wrote, if any (a retry of `runBot`).
pub(in crate::fleet::bots) async fn by_request(
    conn: &mut PgConnection,
    request: Uuid,
) -> Result<Option<Trigger>, Error> {
    let row: Option<TriggerRow> = sqlx::query_as(&format!("{COLUMNS} WHERE request = $1"))
        .bind(request)
        .fetch_optional(conn)
        .await?;
    row.map(TriggerRow::into_trigger).transpose()
}

/// Writes the trigger of the run by hand `request` of `bot` at `at`, with its outcome and reason.
pub(in crate::fleet::bots) async fn add_by_hand(
    conn: &mut PgConnection,
    (bot, request, at): (BotId, Uuid, DateTime<Utc>),
    reference: &str,
    (outcome, reason): (TriggerOutcome, Reason),
) -> Result<BotTriggerId, Error> {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason, request) \
         VALUES ($1, $2, 'manual', $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(bot)
    .bind(reference)
    .bind(at)
    .bind(outcome.as_str())
    .bind(reason.as_str())
    .bind(request)
    .execute(conn)
    .await?;
    Ok(id.into())
}

/// The triggers with these IDs that still exist, in no order.
pub(super) async fn by_ids(db: &PgPool, ids: &[BotTriggerId]) -> Result<Vec<Trigger>, Error> {
    let rows: Vec<TriggerRow> = sqlx::query_as(&format!("{COLUMNS} WHERE id = ANY($1)"))
        .bind(ids)
        .fetch_all(db)
        .await?;
    rows.into_iter().map(TriggerRow::into_trigger).collect()
}

/// One page of the triggers of a bot, newest first, with one row more than `first` when a page
/// follows.
pub(in crate::fleet::bots) async fn triggers(
    db: &PgPool,
    query: &TriggerQuery,
) -> Result<Vec<Trigger>, Error> {
    let (after_at, after_id) = query.after.unzip();
    let rows: Vec<TriggerRow> = sqlx::query_as(
        "SELECT id, bot_id, kind, reference, repository_id, author, author_login, at, outcome, \
         reason, thread FROM bots.triggers \
         WHERE bot_id = $1 AND ($2::text IS NULL OR outcome = $2) \
           AND ($3::timestamptz IS NULL OR (at, id) < ($3, $4)) \
         ORDER BY at DESC, id DESC LIMIT $5",
    )
    .bind(query.bot)
    .bind(query.outcome.map(TriggerOutcome::as_str))
    .bind(after_at)
    .bind(after_id)
    .bind(i64::from(query.first) + 1)
    .fetch_all(db)
    .await?;
    rows.into_iter().map(TriggerRow::into_trigger).collect()
}
