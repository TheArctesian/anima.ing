//! The SQL of the triggers that become runs of bots (THR-265, THR-272, THR-279; task TH193): the
//! triggers that wait for a run, and the move of a trigger to `started` and back. The caller holds
//! the lock of the bot's row for each change. The active run is in `active_run`.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::super::Error;
use super::super::model::{Reason, TriggerKind, TriggerOutcome};
use crate::ids::{BotId, BotTriggerId, DeviceId, RepositoryId};

/// A trigger that waits for a run, with the key of its event of GitHub (none for a time of the
/// schedule and a run by hand).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::fleet::bots) struct Waiting {
    pub id: BotTriggerId,
    pub kind: TriggerKind,
    /// `issue#3`, `pull#12`, `run#123456` or a time: made by the hub.
    pub reference: String,
    pub repository: Option<RepositoryId>,
    pub author: Option<i64>,
    pub author_login: Option<String>,
    pub at: DateTime<Utc>,
    pub key: Option<String>,
}

#[derive(FromRow)]
struct WaitingRow {
    id: Uuid,
    kind: String,
    reference: String,
    repository_id: Option<Uuid>,
    author: Option<i64>,
    author_login: Option<String>,
    at: DateTime<Utc>,
    key: Option<String>,
}

/// The triggers of `bot` that wait for a run, the oldest first (THR-265).
pub(in crate::fleet::bots) async fn waiting(
    conn: &mut PgConnection,
    bot: BotId,
) -> Result<Vec<Waiting>, Error> {
    let rows: Vec<WaitingRow> = sqlx::query_as(
        "SELECT t.id, t.kind, t.reference, t.repository_id, t.author, t.author_login, t.at, \
         e.key FROM bots.triggers AS t \
         LEFT JOIN bots.events AS e ON e.trigger_id = t.id AND e.bot_id = t.bot_id \
         WHERE t.bot_id = $1 AND t.outcome = 'waiting' ORDER BY t.at, t.id",
    )
    .bind(bot)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(Waiting {
                id: row.id.into(),
                kind: TriggerKind::parse(&row.kind).ok_or(Error::Unreadable)?,
                reference: row.reference,
                repository: row.repository_id.map(Into::into),
                author: row.author,
                author_login: row.author_login,
                at: row.at,
                key: row.key,
            })
        })
        .collect()
}

/// Refuses each event of `bot` that waits since `before` or earlier, with `WAITED_TOO_LONG`
/// (THR-265), frees its place among the 20 that may wait, and gives their kinds and references.
pub(in crate::fleet::bots) async fn refuse_waited_events(
    conn: &mut PgConnection,
    bot: BotId,
    before: DateTime<Utc>,
) -> Result<Vec<(TriggerKind, String)>, Error> {
    let refused: Vec<(Uuid, String, String)> = sqlx::query_as(
        "UPDATE bots.triggers SET outcome = 'refused', reason = $3 \
         WHERE bot_id = $1 AND kind <> 'schedule' AND outcome = 'waiting' AND at <= $2 \
         RETURNING id, kind, reference",
    )
    .bind(bot)
    .bind(before)
    .bind(Reason::WaitedTooLong.as_str())
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<Uuid> = refused.iter().map(|(id, _, _)| *id).collect();
    sqlx::query(
        "UPDATE bots.events SET pending = false WHERE bot_id = $1 AND trigger_id = ANY($2)",
    )
    .bind(bot)
    .bind(&ids)
    .execute(conn)
    .await?;
    refused
        .into_iter()
        .map(|(_, kind, reference)| {
            Ok((
                TriggerKind::parse(&kind).ok_or(Error::Unreadable)?,
                reference,
            ))
        })
        .collect()
}

/// When `bot` last started a run on each machine where it ran (a `None` device is the hub).
pub(in crate::fleet::bots) async fn last_runs(
    db: &PgPool,
    bot: BotId,
) -> Result<Vec<(Option<DeviceId>, DateTime<Utc>)>, Error> {
    let rows =
        sqlx::query_as("SELECT device_id, last_run_at FROM bots.machine_runs WHERE bot_id = $1")
            .bind(bot)
            .fetch_all(db)
            .await?;
    Ok(rows)
}

/// Ends the wait of `trigger` of `bot` with no run (Refused or Skipped) and frees its event; `false`
/// when it no longer waits.
pub(in crate::fleet::bots) async fn close(
    conn: &mut PgConnection,
    bot: BotId,
    trigger: BotTriggerId,
    (outcome, reason): (TriggerOutcome, Reason),
) -> Result<bool, Error> {
    let closed = sqlx::query(
        "UPDATE bots.triggers SET outcome = $3, reason = $4 \
         WHERE bot_id = $1 AND id = $2 AND outcome = 'waiting'",
    )
    .bind(bot)
    .bind(trigger)
    .bind(outcome.as_str())
    .bind(reason.as_str())
    .execute(&mut *conn)
    .await?
    .rows_affected()
        == 1;
    sqlx::query("UPDATE bots.events SET pending = false WHERE bot_id = $1 AND trigger_id = $2")
        .bind(bot)
        .bind(trigger)
        .execute(conn)
        .await?;
    Ok(closed)
}

/// Moves a waiting trigger to `started` with the thread of its run, and frees its event.
pub(in crate::fleet::bots) async fn started(
    conn: &mut PgConnection,
    trigger: BotTriggerId,
    thread: Option<Uuid>,
) -> Result<bool, Error> {
    let done = sqlx::query(
        "UPDATE bots.triggers SET outcome = 'started', reason = NULL, thread = $2 \
         WHERE id = $1 AND outcome = 'waiting'",
    )
    .bind(trigger)
    .bind(thread)
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE bots.events SET pending = false WHERE trigger_id = $1")
        .bind(trigger)
        .execute(conn)
        .await?;
    Ok(done.rows_affected() == 1)
}

/// Gives a started trigger back to the wait, with `RUNNER_NOT_READY`, when the runner refused its
/// start (K12 Section 5.4): its event waits again.
pub(in crate::fleet::bots) async fn unstarted(
    conn: &mut PgConnection,
    trigger: BotTriggerId,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE bots.triggers SET outcome = 'waiting', reason = $2, thread = NULL \
         WHERE id = $1 AND outcome = 'started'",
    )
    .bind(trigger)
    .bind(Reason::RunnerNotReady.as_str())
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE bots.events SET pending = true WHERE trigger_id = $1")
        .bind(trigger)
        .execute(conn)
        .await?;
    Ok(())
}

/// The trigger that a run started, by its reference and its repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::fleet::bots) struct Started {
    /// `issue#3`, `pull#12`, `run#123456` or a time: made by the hub.
    pub reference: String,
    pub repository: Option<RepositoryId>,
}

/// The started trigger of `bot` whose thread is one of `threads` (the run, or the thread that its
/// node bound); `None` when none is.
pub(in crate::fleet::bots) async fn started_by(
    db: &PgPool,
    bot: BotId,
    threads: &[Uuid],
) -> Result<Option<Started>, Error> {
    let row: Option<(String, Option<Uuid>)> = sqlx::query_as(
        "SELECT reference, repository_id FROM bots.triggers \
         WHERE bot_id = $1 AND outcome = 'started' AND thread = ANY($2) LIMIT 1",
    )
    .bind(bot)
    .bind(threads)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|(reference, repository)| Started {
        reference,
        repository: repository.map(Into::into),
    }))
}

/// Gives each waiting trigger of `bot` the reason `to` where it has `from`: `LIMITED` while the
/// account of its program is Limited, and `RUNNER_NOT_READY` again after the reset (THR-276).
pub(in crate::fleet::bots) async fn rewait(
    db: &PgPool,
    bot: BotId,
    (from, to): (Reason, Reason),
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE bots.triggers SET reason = $3 \
         WHERE bot_id = $1 AND outcome = 'waiting' AND reason = $2",
    )
    .bind(bot)
    .bind(from.as_str())
    .bind(to.as_str())
    .execute(db)
    .await?;
    Ok(())
}
