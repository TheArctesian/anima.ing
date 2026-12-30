//! A bot that stops itself (THR-297, THR-338; task TH235; OD-THR163): five runs in a row that failed or
//! were lost, or seven days in which its computer was off. The pause, its audit entry and its one
//! notification are written in the transaction that found the cause. The hub never resumes a bot.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    Error,
    model::{Bot, HubPause, PauseCause, RunReason, RunResult},
    store::{self, active_run, pauses as stored},
    trail::{self, HUB_CLIENT},
};
use crate::{
    fleet::{
        events::{Bus, Operator, Trail},
        notifications::{self, BotNotice},
    },
    ids::BotId,
};

/// So many runs in a row that failed or were lost pause a bot (OD-THR163).
pub const FAILURES: i64 = 5;

/// So many days with its computer off, in which a trigger was refused, pause a bot.
pub const DAYS_OFF: i64 = 7;

/// Whether a run with this result counts for [`FAILURES`].
#[must_use]
pub const fn counts(result: RunResult) -> bool {
    matches!(result, RunResult::Failed | RunResult::Lost)
}

/// Ends the active run of a bot with `reason` when it is still `run`, and pauses the bot when that was
/// the last of [`FAILURES`] runs in a row. Returns whether this call ended the run.
///
/// # Errors
/// `Database`, `Unreadable` or `Audit`: the caller rolls the transaction back, so the run stays active
/// and its end is read again.
pub(super) async fn end_run(
    conn: &mut PgConnection,
    bus: &Bus,
    ((id, run), reason): ((BotId, Uuid), RunReason),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    if !active_run::release(&mut *conn, (id, run), reason, now).await? {
        return Ok(false);
    }
    if !counts(reason.result()) {
        return Ok(true);
    }
    let runs = stored::failures_in_a_row(conn, id).await?;
    if runs < FAILURES {
        return Ok(true);
    }
    let cause = HubPause {
        cause: PauseCause::Failures,
        last: Some(reason),
        at: now,
    };
    let notice = |bot| BotNotice::PausedAfterFailures {
        bot,
        runs,
        last: reason.words(),
    };
    pause(conn, (bus, id), (cause, notice), now).await?;
    Ok(true)
}

/// Pauses `bot` when its computer is silent for [`DAYS_OFF`] days, `since` then, and a trigger of these
/// days was refused. A resume starts the days again. The caller holds the lock of the bot.
///
/// # Errors
/// `Database`, `Unreadable` or `Audit`.
pub(super) async fn computer_off(
    conn: &mut PgConnection,
    bus: &Bus,
    (bot, since): (&Bot, DateTime<Utc>),
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let from = stored::resumed_at(conn, bot.id)
        .await?
        .map_or(since, |at| at.max(since));
    if bot.paused
        || now - from < TimeDelta::days(DAYS_OFF)
        || !stored::refused_since(conn, bot.id, from).await?
    {
        return Ok(());
    }
    let cause = HubPause {
        cause: PauseCause::ComputerOff,
        last: None,
        at: now,
    };
    let notice = |bot| BotNotice::PausedComputerOff {
        bot,
        days: DAYS_OFF,
    };
    pause(conn, (bus, bot.id), (cause, notice), now).await
}

/// Pauses the bot, with one audit entry and one notification; a bot that is paused stays as it is.
async fn pause(
    conn: &mut PgConnection,
    (bus, id): (&Bus, BotId),
    (cause, notice): (HubPause, impl FnOnce(String) -> BotNotice),
    now: DateTime<Utc>,
) -> Result<(), Error> {
    if !stored::pause(conn, id, cause).await? {
        return Ok(());
    }
    let bot = store::get(conn, id, false).await?.ok_or(Error::NotFound)?;
    let notice = notice(bot.definition.name.clone());
    notifications::queue_bot_notice(conn, (&notice, now))
        .await
        .map_err(Error::Notice)?;
    // Last: an audit entry holds the lock of the audit chain until the transaction ends.
    Trail::new(bus, (Operator::hub(), HUB_CLIENT), now)
        .write(conn, trail::paused_by_hub(&bot, cause.cause))
        .await
        .map_err(Error::Audit)
}
