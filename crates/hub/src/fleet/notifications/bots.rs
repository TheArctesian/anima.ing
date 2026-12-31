//! What the hub says about a bot of Code by itself, in the outbox (THR-297, THR-298, THR-338): a bot
//! that it paused, and the missed times of one day. It follows a reminder: the hub words the title and
//! the body, and each channel that is on by default gets it. It names bots, counts and a day, never a
//! prompt, a reply or an error (LOG-007).

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Error, NewOutbox, NotificationKind, OutboxId, store};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BotNotice {
    /// Runs in a row failed or were lost; the text is the fixed words of the reason of the last one.
    PausedAfterFailures {
        bot: String,
        runs: i64,
        last: String,
    },
    /// The computer of the bot was off for this many days.
    PausedComputerOff { bot: String, days: i64 },
    /// The times of one day that the hub did not handle in time, and the bots that have them.
    Missed {
        day: NaiveDate,
        times: i64,
        bots: Vec<String>,
    },
}

impl BotNotice {
    const fn kind(&self) -> NotificationKind {
        match self {
            Self::PausedAfterFailures { .. } | Self::PausedComputerOff { .. } => {
                NotificationKind::BotPaused
            }
            Self::Missed { .. } => NotificationKind::BotMissed,
        }
    }

    fn title(&self) -> String {
        match self {
            Self::PausedAfterFailures { bot, .. } | Self::PausedComputerOff { bot, .. } => {
                format!("Bot {bot} is paused")
            }
            Self::Missed { day, times: 1, .. } => format!("1 planned run was missed on {day}"),
            Self::Missed { day, times, .. } => {
                format!("{times} planned runs were missed on {day}")
            }
        }
    }

    fn body(&self) -> String {
        match self {
            Self::PausedAfterFailures { bot, runs, last } => format!(
                "The last {runs} runs of {bot} failed or were lost. The last reason: {last}. Resume it in Code when the cause is corrected."
            ),
            Self::PausedComputerOff { bot, days } => format!(
                "The computer of {bot} was off for {days} days, so none of its runs started. Resume it in Code when the computer is back."
            ),
            Self::Missed { bots, .. } => format!(
                "The hub did not start them on time. Bots: {}. Each bot makes at most one run for all the times that it missed.",
                bots.join(", ")
            ),
        }
    }
}

/// Queues one row for each channel that is on by default; returns the number of rows.
///
/// # Errors
/// `Database` when a read or a write fails.
pub async fn queue_bot_notice(
    conn: &mut PgConnection,
    (notice, now): (&BotNotice, DateTime<Utc>),
) -> Result<u32, Error> {
    let words = (notice.title(), notice.body());
    queue(conn, (notice.kind(), words), now).await
}

/// Queues one row of `kind` with the words of the hub for each channel that is on by default.
pub(super) async fn queue(
    conn: &mut PgConnection,
    (kind, (title, body)): (NotificationKind, (String, String)),
    now: DateTime<Utc>,
) -> Result<u32, Error> {
    let mut rows = 0;
    for channel in store::on_by_default(&mut *conn).await? {
        let row = NewOutbox {
            id: OutboxId::from(Uuid::now_v7()),
            channel,
            check: None,
            kind,
            payload: json!({ "title": title, "body": body }),
        };
        store::insert_outbox(conn, &row, now).await?;
        rows += 1;
    }
    Ok(rows)
}
