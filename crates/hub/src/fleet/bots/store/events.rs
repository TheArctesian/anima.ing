//! The SQL of the events of GitHub that bots used, of the cursors of the reads, and of the
//! triggers that the events write (THR-265, THR-267, THR-279, THR-280).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::super::Error;
use super::super::model::{Reason, TriggerKind, TriggerOutcome};
use crate::ids::{BotId, BotTriggerId, RepositoryId};

/// The list of a repository whose read has a cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet::bots) enum List {
    Comments,
    Opened,
}

impl List {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Comments => "comments",
            Self::Opened => "opened",
        }
    }
}

/// Where the last read of `list` of `repository` ended; `None` before the first read.
pub(in crate::fleet::bots) async fn cursor(
    db: &PgPool,
    repository: RepositoryId,
    list: List,
) -> Result<Option<DateTime<Utc>>, Error> {
    let since = sqlx::query_scalar(
        "SELECT since FROM bots.event_cursors WHERE repository_id = $1 AND list = $2",
    )
    .bind(repository)
    .bind(list.as_str())
    .fetch_optional(db)
    .await?;
    Ok(since)
}

/// Keeps where the next read of `list` of `repository` starts.
pub(in crate::fleet::bots) async fn set_cursor(
    db: &PgPool,
    repository: RepositoryId,
    list: List,
    since: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO bots.event_cursors (repository_id, list, since) VALUES ($1, $2, $3) \
         ON CONFLICT (repository_id, list) DO UPDATE SET since = EXCLUDED.since",
    )
    .bind(repository)
    .bind(list.as_str())
    .bind(since)
    .execute(db)
    .await?;
    Ok(())
}

/// Takes the event `key` for `bot` one time only (THR-267, as WHK-005): `false` when the bot
/// already used it. The bot's row is locked by the caller, so two readers take it once.
pub(in crate::fleet::bots) async fn take(
    conn: &mut PgConnection,
    bot: BotId,
    key: &str,
    at: DateTime<Utc>,
) -> Result<bool, Error> {
    let taken = sqlx::query(
        "INSERT INTO bots.events (bot_id, key, pending, at) VALUES ($1, $2, false, $3) \
         ON CONFLICT (bot_id, key) DO NOTHING",
    )
    .bind(bot)
    .bind(key)
    .bind(at)
    .execute(conn)
    .await?;
    Ok(taken.rows_affected() == 1)
}

/// The count of the events of `bot` that wait for a run (THR-265).
pub(in crate::fleet::bots) async fn pending(
    conn: &mut PgConnection,
    bot: BotId,
) -> Result<i64, Error> {
    let count =
        sqlx::query_scalar("SELECT count(*) FROM bots.events WHERE bot_id = $1 AND pending")
            .bind(bot)
            .fetch_one(conn)
            .await?;
    Ok(count)
}

/// Marks the event `key` of `bot` as waiting for a run, with the trigger that the Home shows.
pub(in crate::fleet::bots) async fn keep_pending(
    conn: &mut PgConnection,
    (bot, key): (BotId, &str),
    trigger: BotTriggerId,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE bots.events SET pending = true, trigger_id = $3 WHERE bot_id = $1 AND key = $2",
    )
    .bind(bot)
    .bind(key)
    .bind(trigger)
    .execute(conn)
    .await?;
    Ok(())
}

/// A trigger of an event of GitHub, as the Home shows it. No text of GitHub but the login.
pub(in crate::fleet::bots) struct NewTrigger<'a> {
    pub bot: BotId,
    pub kind: TriggerKind,
    pub reference: &'a str,
    pub repository: RepositoryId,
    pub author: Option<i64>,
    pub author_login: Option<&'a str>,
    pub at: DateTime<Utc>,
    pub outcome: TriggerOutcome,
    pub reason: Reason,
}

/// Writes the trigger and gives its ID.
pub(in crate::fleet::bots) async fn add_trigger(
    conn: &mut PgConnection,
    trigger: &NewTrigger<'_>,
) -> Result<BotTriggerId, Error> {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, repository_id, author, \
         author_login, at, outcome, reason) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(id)
    .bind(trigger.bot)
    .bind(trigger.kind.as_str())
    .bind(trigger.reference)
    .bind(trigger.repository)
    .bind(trigger.author)
    .bind(trigger.author_login)
    .bind(trigger.at)
    .bind(trigger.outcome.as_str())
    .bind(trigger.reason.as_str())
    .execute(conn)
    .await?;
    Ok(id.into())
}

/// Counts one trigger that came while `bot` was paused (THR-279). The revision stays: the
/// count is not a change of the bot.
pub(in crate::fleet::bots) async fn count_skipped(
    conn: &mut PgConnection,
    bot: BotId,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE bots.bots SET skipped_while_paused = skipped_while_paused + 1 WHERE id = $1",
    )
    .bind(bot)
    .execute(conn)
    .await?;
    Ok(())
}

/// Keeps the last login that the hub saw for an account on "Who may ask" of `bot`: data that
/// is never compared (THR-268).
pub(in crate::fleet::bots) async fn saw_login(
    conn: &mut PgConnection,
    (bot, account): (BotId, i64),
    login: &str,
) -> Result<(), Error> {
    sqlx::query("UPDATE bots.askers SET login = $3 WHERE bot_id = $1 AND account = $2")
        .bind(bot)
        .bind(account)
        .bind(login)
        .execute(conn)
        .await?;
    Ok(())
}

/// The refusals of strangers (an account not on the list, or a fork) of `bot` since `since`, by
/// the time of their events (TH198).
pub(in crate::fleet::bots) async fn refused_lately(
    conn: &mut PgConnection,
    bot: BotId,
    since: DateTime<Utc>,
) -> Result<i64, Error> {
    let count = sqlx::query_scalar(
        "SELECT count(*) FROM bots.triggers WHERE bot_id = $1 AND outcome = 'refused' \
         AND reason IN ('not_on_list', 'fork') AND at >= $2",
    )
    .bind(bot)
    .bind(since)
    .fetch_one(conn)
    .await?;
    Ok(count)
}

/// Deletes the key of each used event older than `keys` that waits for no run, and each refused
/// trigger older than `refused`. Returns the rows deleted.
pub(in crate::fleet::bots) async fn forget(
    db: &PgPool,
    keys: DateTime<Utc>,
    refused: DateTime<Utc>,
) -> Result<u64, Error> {
    let mut tx = db.begin().await?;
    let events = sqlx::query("DELETE FROM bots.events WHERE NOT pending AND at < $1")
        .bind(keys)
        .execute(&mut *tx)
        .await?;
    let triggers =
        sqlx::query("DELETE FROM bots.triggers WHERE outcome IN ('refused', 'missed') AND at < $1")
            .bind(refused)
            .execute(&mut *tx)
            .await?;
    tx.commit().await?;
    Ok(events.rows_affected() + triggers.rows_affected())
}

/// The last trigger of a bot for one workstream.
#[derive(Clone, Copy, Debug)]
pub(in crate::fleet::bots) struct LastWake {
    pub outcome: TriggerOutcome,
    pub at: DateTime<Utc>,
    /// Its run was refused before a program started.
    pub not_started: bool,
}

/// The outcome and the time of the last trigger of `bot` for the workstream `reference`.
pub(in crate::fleet::bots) async fn last_wake(
    conn: &mut PgConnection,
    bot: BotId,
    reference: &str,
) -> Result<Option<LastWake>, Error> {
    let last: Option<(String, DateTime<Utc>, bool)> = sqlx::query_as(
        "SELECT wake.outcome, wake.at, EXISTS (SELECT 1 FROM bots.runs AS run \
             WHERE run.trigger_id = wake.id AND run.result = 'refused') \
         FROM bots.triggers AS wake WHERE wake.bot_id = $1 AND wake.kind = 'workstream' \
         AND wake.reference = $2 ORDER BY wake.at DESC, wake.id DESC LIMIT 1",
    )
    .bind(bot)
    .bind(reference)
    .fetch_optional(conn)
    .await?;
    last.map(|(outcome, at, not_started)| {
        let outcome = TriggerOutcome::parse(&outcome).ok_or(Error::Unreadable)?;
        Ok(LastWake {
            outcome,
            at,
            not_started,
        })
    })
    .transpose()
}

/// Writes the trigger of a workstream. It has no repository and no author.
pub(in crate::fleet::bots) async fn add_wake(
    conn: &mut PgConnection,
    (bot, reference): (BotId, &str),
    (outcome, reason): (TriggerOutcome, Reason),
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason) \
         VALUES ($1, $2, 'workstream', $3, $4, $5, $6)",
    )
    .bind(Uuid::now_v7())
    .bind(bot)
    .bind(reference)
    .bind(now)
    .bind(outcome.as_str())
    .bind(reason.as_str())
    .execute(conn)
    .await?;
    Ok(())
}
