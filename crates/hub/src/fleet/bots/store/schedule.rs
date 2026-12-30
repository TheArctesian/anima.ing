//! The SQL of the times of the schedule in `bots.triggers` (THR-265, THR-266, THR-280). A time is a
//! trigger of the kind `schedule` whose `at` is the time and whose `reference` is that time in RFC
//! 3339; a time that waits is one whose outcome is `waiting`.

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::super::Error;
use super::super::model::{Reason, TriggerKind, TriggerOutcome};
use crate::ids::{BotId, BotTriggerId};

/// The last time of the schedule that the hub handled for `bot`; `None` before the first.
pub(in crate::fleet::bots) async fn last_time(
    conn: &mut PgConnection,
    bot: BotId,
) -> Result<Option<DateTime<Utc>>, Error> {
    let at = sqlx::query_scalar(
        "SELECT max(at) FROM bots.triggers WHERE bot_id = $1 AND kind = 'schedule'",
    )
    .bind(bot)
    .fetch_one(conn)
    .await?;
    Ok(at)
}

/// Whether a time of the schedule of `bot` waits for a run (THR-265: at most one).
pub(in crate::fleet::bots) async fn waiting(
    conn: &mut PgConnection,
    bot: BotId,
) -> Result<bool, Error> {
    let waits = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM bots.triggers \
         WHERE bot_id = $1 AND kind = 'schedule' AND outcome = 'waiting')",
    )
    .bind(bot)
    .fetch_one(conn)
    .await?;
    Ok(waits)
}

/// Refuses each time of `bot` that waits since `before` or earlier, with `WAITED_TOO_LONG`
/// (THR-265), and gives their references. `down` says that the node of the bot is down now (THR-338).
pub(in crate::fleet::bots) async fn refuse_waited(
    conn: &mut PgConnection,
    (bot, down): (BotId, bool),
    before: DateTime<Utc>,
) -> Result<Vec<String>, Error> {
    let references = sqlx::query_scalar(
        "UPDATE bots.triggers SET outcome = 'refused', reason = $3, machine_down = $4 \
         WHERE bot_id = $1 AND kind = 'schedule' AND outcome = 'waiting' AND at <= $2 \
         RETURNING reference",
    )
    .bind(bot)
    .bind(before)
    .bind(Reason::WaitedTooLong.as_str())
    .bind(down)
    .fetch_all(conn)
    .await?;
    Ok(references)
}

/// Writes the trigger of the time `at` of `bot`, with its outcome and reason, and the day of a time that
/// the hub handled too late (THR-298), and gives its ID.
pub(in crate::fleet::bots) async fn add(
    conn: &mut PgConnection,
    (bot, at, reference): (BotId, DateTime<Utc>, &str),
    ((outcome, reason), late_on): ((TriggerOutcome, Reason), Option<NaiveDate>),
) -> Result<BotTriggerId, Error> {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason, late_on) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(bot)
    .bind(TriggerKind::Schedule.as_str())
    .bind(reference)
    .bind(at)
    .bind(outcome.as_str())
    .bind(reason.as_str())
    .bind(late_on)
    .execute(conn)
    .await?;
    Ok(id.into())
}
