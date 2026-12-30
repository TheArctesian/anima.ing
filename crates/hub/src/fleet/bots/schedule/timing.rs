//! One round of the schedule for one bot, in one transaction: the bot is locked, a time that
//! waited 24 hours is refused, the last due time is found, the gate decides, and the trigger, the
//! count of a pause and the audit entries are written together (THR-265, THR-266, THR-279,
//! THR-280).

use chrono::{DateTime, NaiveDate, SecondsFormat, TimeDelta, Utc};
use sqlx::PgConnection;

use super::{Tick, Ticking, WAIT_MOST, gate, node::Node, times};
use crate::fleet::bots::{
    Error,
    events::Verdict,
    model::{Bot, Reason, Schedule, TriggerOutcome},
    pauses,
    store::{self, events::count_skipped, schedule},
    trail::{self, HUB_CLIENT},
};
use crate::fleet::events::{Operator, Trail, TrailEntry};

/// A time of the schedule must have its trigger within this time, else it is missed or late (THR-298).
const ON_TIME: TimeDelta = TimeDelta::minutes(15);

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
    let refused = refuse_waited(ticking, &mut tx, &bot, now).await?;
    let (times, missed) = take_times(ticking, &mut tx, (&bot, node), now).await?;
    // After the times: those that came before the pause are still handled as such.
    if let Some(since) = node.and_then(|node| node.silent_since)
        && now - ticking.started >= ON_TIME
    {
        pauses::computer_off(&mut tx, &ticking.bus, (&bot, since), now).await?;
    }
    tx.commit().await?;
    Ok(Tick {
        times,
        missed,
        refused,
        ..Tick::default()
    })
}

/// Refuses the times of `bot` that waited 24 hours (THR-265). Returns the count.
async fn refuse_waited(
    ticking: &Ticking,
    conn: &mut PgConnection,
    bot: &Bot,
    now: DateTime<Utc>,
) -> Result<usize, Error> {
    let waited = schedule::refuse_waited(&mut *conn, bot.id, now - WAIT_MOST).await?;
    let refused = (TriggerOutcome::Refused, Reason::WaitedTooLong);
    for reference in &waited {
        let entry = trail::scheduled(bot, reference, refused);
        audit(ticking, &mut *conn, entry, now).await?;
    }
    Ok(waited.len())
}

/// Writes the trigger of the last time that came, and of each time before it that the hub missed. Returns
/// the count of each.
async fn take_times(
    ticking: &Ticking,
    conn: &mut PgConnection,
    (bot, node): (&Bot, Option<Node>),
    now: DateTime<Utc>,
) -> Result<(usize, usize), Error> {
    let times = due(&mut *conn, bot, now).await?;
    let Some((due, before)) = times.split_last() else {
        return Ok((0, 0));
    };
    let mut missed = 0;
    for time in before {
        missed += miss(ticking, &mut *conn, (bot, *time), now).await?;
    }
    // It came before the hub paused the bot: it is a missed time and no skipped one.
    if bot.paused && late_on(bot, *due, now).is_some() {
        missed += miss(ticking, conn, (bot, *due), now).await?;
        return Ok((0, missed));
    }
    let waiting = schedule::waiting(&mut *conn, bot.id).await?;
    let verdict = gate::verdict(bot, node, waiting);
    let reference = due.to_rfc3339_opts(SecondsFormat::Secs, true);
    let outcome = (verdict.trigger(), late_on(bot, *due, now));
    schedule::add(&mut *conn, (bot.id, *due, &reference), outcome).await?;
    if verdict == Verdict::Skipped(Reason::Paused) {
        count_skipped(&mut *conn, bot.id).await?;
    }
    let entry = trail::scheduled(bot, &reference, verdict.trigger());
    audit(ticking, conn, entry, now).await?;
    Ok((1, missed))
}

/// Writes the trigger of a time of the schedule that starts no run, because the hub did not handle it
/// in time (THR-298). A time that came while the bot was paused is not missed. Returns the count.
async fn miss(
    ticking: &Ticking,
    conn: &mut PgConnection,
    (bot, time): (&Bot, DateTime<Utc>),
    now: DateTime<Utc>,
) -> Result<usize, Error> {
    let Some(day) = late_on(bot, time, now) else {
        return Ok(0);
    };
    let reference = time.to_rfc3339_opts(SecondsFormat::Secs, true);
    let missed = (TriggerOutcome::Missed, Reason::NotHandled);
    schedule::add(conn, (bot.id, time, &reference), (missed, Some(day))).await?;
    audit(
        ticking,
        conn,
        trail::scheduled(bot, &reference, missed),
        now,
    )
    .await?;
    Ok(1)
}

/// The day of a time that the hub handles too late; `None` for one that is on time, and for one that
/// came while the bot was paused. A pause of the person is a change of the bot, so [`due`] gives no
/// time before it; a pause of the hub is not.
fn late_on(bot: &Bot, time: DateTime<Utc>, now: DateTime<Utc>) -> Option<NaiveDate> {
    let schedule: &Schedule = bot.definition.schedule.as_ref()?;
    let paused = bot.paused && bot.hub_pause.is_none_or(|pause| time >= pause.at);
    (!paused && now - time > ON_TIME).then(|| times::day_of(schedule, time))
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

/// The times of the schedule of `bot` that came after the last one the hub handled and
/// after the last change of the bot, and not after `now`, in order. The last one gives the one run.
async fn due(
    conn: &mut PgConnection,
    bot: &Bot,
    now: DateTime<Utc>,
) -> Result<Vec<DateTime<Utc>>, Error> {
    let Some(schedule) = &bot.definition.schedule else {
        return Ok(Vec::new());
    };
    let last = schedule::last_time(conn, bot.id).await?;
    let since = last.map_or(bot.changed_at, |last| last.max(bot.changed_at));
    Ok(times::came(schedule, since, now))
}
