//! The wake of the lead of a workstream (WKS-012, WKS-046, WKS-049): one trigger for all the facts
//! that came. The workstreams say when; this file says what the bot does with it.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::gate::{Verdict, waits_for};
use crate::fleet::{
    bots::{
        Error,
        model::{Bot, Place, Reason, TriggerKind, TriggerOutcome},
        store::{self, events as stored},
        trail::{self, HUB_CLIENT},
    },
    events::{Bus, Operator, Trail},
};
use crate::ids::BotId;

/// A refused wake is not written again in this time.
const REFUSED_AGAIN: TimeDelta = TimeDelta::hours(24);
/// A computer that did not start the last run is asked again after this time.
const NOT_STARTED_AGAIN: TimeDelta = TimeDelta::hours(1);
/// The least time between two wakes for one workstream: a fact that comes and goes, or a computer that
/// fails each start, does not keep a lead at work.
const WAKES_APART: TimeDelta = TimeDelta::minutes(5);

/// What a wake of `bot` does now; `None` when the facts wait for a later round. `last` is the last
/// trigger of the same workstream.
fn verdict(bot: &Bot, last: Option<stored::LastWake>, now: DateTime<Utc>) -> Option<Verdict> {
    if bot.paused || bot.active_run.is_some() {
        return None;
    }
    if let Some(last) = last {
        let apart = match last.outcome {
            TriggerOutcome::Waiting => return None,
            TriggerOutcome::Refused => REFUSED_AGAIN,
            _ if last.not_started => NOT_STARTED_AGAIN,
            _ => WAKES_APART,
        };
        if now - last.at < apart {
            return None;
        }
    }
    Some(if bot.definition.place == Place::Hub {
        Verdict::Refused(Reason::LeadNeedsComputer)
    } else {
        Verdict::Waits(waits_for(bot))
    })
}

/// Writes one trigger of `bot` for `workstream`, when the bot can take one now. Returns whether a run
/// waits because of this call.
///
/// # Errors
/// `Database`, `Unreadable` or `Audit`.
pub async fn wake(
    conn: &mut PgConnection,
    bus: &Bus,
    (bot, workstream): (BotId, Uuid),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let Some(bot) = store::get(conn, bot, true).await? else {
        return Ok(false);
    };
    let reference = workstream.to_string();
    let last = stored::last_wake(conn, bot.id, &reference).await?;
    let Some(verdict) = verdict(&bot, last, now) else {
        return Ok(false);
    };
    stored::add_wake(conn, (bot.id, &reference), verdict.trigger(), now).await?;
    let entry = trail::decided(
        &bot,
        (TriggerKind::Workstream, &reference),
        verdict.trigger(),
    );
    Trail::new(bus, (Operator::hub(), HUB_CLIENT), now)
        .write(conn, entry)
        .await
        .map_err(Error::Audit)?;
    Ok(matches!(verdict, Verdict::Waits(_)))
}
