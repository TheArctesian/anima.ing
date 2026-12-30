//! The SQL of a pause that the hub makes (THR-297, THR-338; task TH235), and of the days whose missed
//! times were told (THR-298). The caller holds the lock of the bot's row.

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgConnection;

use super::super::{
    Error,
    model::{HubPause, Reason, RunReason},
};
use crate::ids::BotId;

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

/// The last resume of `bot`; `None` before the first.
pub(in crate::fleet::bots) async fn resumed_at(
    conn: &mut PgConnection,
    bot: BotId,
) -> Result<Option<DateTime<Utc>>, Error> {
    let at = sqlx::query_scalar("SELECT failures_from FROM bots.bots WHERE id = $1")
        .bind(bot)
        .fetch_one(conn)
        .await?;
    Ok(at)
}

/// Whether a trigger of `bot` that came at `from` or later was refused because it waited too long
/// (THR-338).
pub(in crate::fleet::bots) async fn refused_since(
    conn: &mut PgConnection,
    bot: BotId,
    from: DateTime<Utc>,
) -> Result<bool, Error> {
    let refused = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM bots.triggers \
         WHERE bot_id = $1 AND outcome = 'refused' AND reason = $3 AND at >= $2)",
    )
    .bind(bot)
    .bind(from)
    .bind(Reason::WaitedTooLong.as_str())
    .fetch_one(conn)
    .await?;
    Ok(refused)
}

/// Pauses `bot` with the cause of the hub; `false` when it is paused already. `changed_at` stays: the
/// times of the schedule that came before the pause are still due (THR-298).
pub(in crate::fleet::bots) async fn pause(
    conn: &mut PgConnection,
    bot: BotId,
    pause: HubPause,
) -> Result<bool, Error> {
    let done = sqlx::query(
        "UPDATE bots.bots SET paused = true, pause_cause = $2, pause_reason = $3, \
         pause_at = $4, revision = revision + 1 WHERE id = $1 AND NOT paused",
    )
    .bind(bot)
    .bind(pause.cause.as_str())
    .bind(pause.last.map(RunReason::as_str))
    .bind(pause.at)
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
