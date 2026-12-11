//! One round of the schedule for one bot, in one transaction: the bot is locked, a time that
//! waited 24 hours is refused, the last due time is found, the gate decides, and the trigger, the
//! count of a pause and the audit entries are written together (THR-265, THR-266, THR-279,
//! THR-280).

use chrono::{DateTime, SecondsFormat, Utc};
use sqlx::PgConnection;

use super::{Tick, Ticking, WAIT_MOST, gate, node::Node, times};
use crate::fleet::bots::{
    Error,
    events::Verdict,
    model::{Bot, Reason, TriggerOutcome},
    store::{self, events::count_skipped, schedule},
    trail::{self, HUB_CLIENT},
};
use crate::fleet::events::{Operator, Trail, TrailEntry};

/// Handles the schedule of `listed` at `now`, with the facts of its node (`None` on the hub).
/// The bot is read again under its lock; a bot that is gone, or whose place changed since the
/// list, is left for the next round, which reads the facts of its new node.
///
/// # Errors
/// `Database`, `Unreadable` or `Audit`; the transaction is rolled back, and the next round finds
/// the same time due again.
pub(super) async fn time(
    ticking: &Ticking,
    (listed, node): (&Bot, Option<Node>),
    now: DateTime<Utc>,
) -> Result<Tick, Error> {
    let mut tx = ticking.pool.begin().await?;
    let Some(bot) = store::get(&mut tx, listed.id, true).await? else {
        return Ok(Tick::default());
    };
    if bot.definition.place != listed.definition.place {
        return Ok(Tick::default());
    }
    let mut tick = Tick::default();
    let refused = (TriggerOutcome::Refused, Reason::WaitedTooLong);
    for reference in schedule::refuse_waited(&mut tx, bot.id, now - WAIT_MOST).await? {
        let entry = trail::scheduled(&bot, &reference, refused);
        audit(ticking, &mut tx, entry, now).await?;
        tick.refused += 1;
    }
    if let Some(due) = due(&mut tx, &bot, now).await? {
        let verdict = gate::verdict(&bot, node, schedule::waiting(&mut tx, bot.id).await?);
        let reference = due.to_rfc3339_opts(SecondsFormat::Secs, true);
        schedule::add(&mut tx, (bot.id, due, &reference), verdict.trigger()).await?;
        if verdict == Verdict::Skipped(Reason::Paused) {
            count_skipped(&mut tx, bot.id).await?;
        }
        let entry = trail::scheduled(&bot, &reference, verdict.trigger());
        audit(ticking, &mut tx, entry, now).await?;
        tick.times += 1;
    }
    tx.commit().await?;
    Ok(tick)
}

async fn audit(
    ticking: &Ticking,
    conn: &mut PgConnection,
    entry: TrailEntry,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    Trail::new(&ticking.bus, (Operator::hub(), HUB_CLIENT), now)
        .write(conn, entry)
        .await
        .map_err(Error::Audit)
}

/// The last time of the schedule of `bot` that came after the last one the hub handled and
/// after the last change of the bot, and not after `now`: one time, however many were missed.
async fn due(
    conn: &mut PgConnection,
    bot: &Bot,
    now: DateTime<Utc>,
) -> Result<Option<DateTime<Utc>>, Error> {
    let Some(schedule) = &bot.definition.schedule else {
        return Ok(None);
    };
    let last = schedule::last_time(conn, bot.id).await?;
    let since = last.map_or(bot.changed_at, |last| last.max(bot.changed_at));
    Ok(times::latest_due(schedule, since, now))
}
