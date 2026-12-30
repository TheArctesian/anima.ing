//! The SQL of a pause that the hub makes (THR-297, THR-338; task TH235), and of the days whose missed
//! times were told (THR-298). The caller holds the lock of the bot's row.

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgConnection;

use super::super::{
    Error,
    model::{HubPause, RunReason},
};
use crate::ids::{BotId, BotTriggerId};

/// The runs of `bot` that failed or were lost after its last run that succeeded and after its last
/// resume (THR-297). A run with a different result does not count and does not set the count to 0.
pub(in crate::fleet::bots) async fn failures_in_a_row(
    conn: &mut PgConnection,
    bot: BotId,
) -> Result<i64, Error> {
    let count = sqlx::query_scalar(
        "SELECT count(*) FROM bots.runs AS r WHERE r.bot_id = $1 AND r.result IN ('failed', 'lost') \
         AND r.ended_at > coalesce(greatest( \
             (SELECT max(ended_at) FROM bots.runs WHERE bot_id = $1 AND result = 'succeeded'), \
             (SELECT failures_from FROM bots.bots WHERE id = $1)), '-infinity')",
    )
    .bind(bot)
    .fetch_one(conn)
    .await?;
    Ok(count)
}

/// Whether each trigger of `bot` that needed its computer was refused because the computer was down,
/// from `since` or earlier until now (THR-338). A trigger that was refused before a computer
/// mattered (`not_on_list`, `fork`, `edited`), one that found the place of the wait full, one that
/// still waits and a missed time say nothing of the computer.
pub(in crate::fleet::bots) async fn computer_off_since(
    conn: &mut PgConnection,
    bot: BotId,
    since: DateTime<Utc>,
) -> Result<bool, Error> {
    let off = sqlx::query_scalar(
        "SELECT coalesce(min(t.at) <= $2, false) FROM bots.triggers AS t \
         WHERE t.bot_id = $1 AND t.machine_down AND t.at > coalesce(greatest( \
             (SELECT max(o.at) FROM bots.triggers AS o WHERE o.bot_id = $1 AND ( \
                 o.outcome IN ('started', 'skipped') OR (o.outcome = 'refused' AND NOT o.machine_down \
                     AND o.reason NOT IN ('not_on_list', 'fork', 'edited', 'pending_full')))), \
             (SELECT failures_from FROM bots.bots WHERE id = $1)), '-infinity')",
    )
    .bind(bot)
    .bind(since)
    .fetch_one(conn)
    .await?;
    Ok(off)
}

/// Says of these refused triggers that the computer of their bot was down.
pub(in crate::fleet::bots) async fn mark_computer_down(
    conn: &mut PgConnection,
    triggers: &[BotTriggerId],
) -> Result<(), Error> {
    sqlx::query("UPDATE bots.triggers SET machine_down = true WHERE id = ANY($1)")
        .bind(triggers)
        .execute(conn)
        .await?;
    Ok(())
}

/// Pauses `bot` with the cause of the hub; `false` when it is paused already.
pub(in crate::fleet::bots) async fn pause(
    conn: &mut PgConnection,
    bot: BotId,
    pause: HubPause,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let done = sqlx::query(
        "UPDATE bots.bots SET paused = true, pause_cause = $2, pause_reason = $3, \
         revision = revision + 1, changed_at = $4 WHERE id = $1 AND NOT paused",
    )
    .bind(bot)
    .bind(pause.cause.as_str())
    .bind(pause.last.map(RunReason::as_str))
    .bind(now)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// The missed times of one day that were not told yet.
#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub(in crate::fleet::bots) struct MissedDay {
    pub day: NaiveDate,
    pub times: i64,
    /// The names of the bots, in order.
    pub bots: Vec<String>,
}

/// Takes each day with late times that was not told, and marks it as told at `now`: a day is told
/// one time (THR-298).
pub(in crate::fleet::bots) async fn take_missed_days(
    conn: &mut PgConnection,
    now: DateTime<Utc>,
) -> Result<Vec<MissedDay>, Error> {
    let days = sqlx::query_as(
        "WITH told AS ( \
             INSERT INTO bots.missed_days (day, told_at) \
             SELECT DISTINCT late_on, $1::timestamptz FROM bots.triggers AS t \
             WHERE late_on IS NOT NULL \
               AND NOT EXISTS (SELECT 1 FROM bots.missed_days AS d WHERE d.day = t.late_on) \
             ON CONFLICT DO NOTHING RETURNING day \
         ) SELECT told.day, count(*) AS times, array_agg(DISTINCT b.name ORDER BY b.name) AS bots \
         FROM told JOIN bots.triggers AS t ON t.late_on = told.day \
         JOIN bots.bots AS b ON b.id = t.bot_id GROUP BY told.day ORDER BY told.day",
    )
    .bind(now)
    .fetch_all(conn)
    .await?;
    Ok(days)
}
