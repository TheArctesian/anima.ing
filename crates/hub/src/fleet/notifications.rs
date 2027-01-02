//! Notifications (NOT-001 to NOT-007): the channels an operator sets up, the decision of what
//! to send when a check changes state, and the deliveries that send it.
//!
//! A channel's secrets are sealed by `sealing` and never leave the hub (SEC-003, SEC-005).

mod accounts;
mod application;
mod bots;
mod channels;
mod decision;
mod dispatch;
mod egress;
mod encode;
mod expiry;
pub mod graphql;
pub mod mobile;
mod model;
mod observe;
mod reminder;
mod sealing;
mod store;
mod template;
#[cfg(test)]
mod tests;

use chrono::{DateTime, Days, DurationRound, NaiveDate, TimeDelta, Utc};
use sqlx::PgPool;

use crate::fleet::credentials;

pub use accounts::{AccountEnd, AccountNotice, queue_account_notice};
pub use application::{ApplicationFailed, queue_application_failed};
pub use bots::{BotNotice, queue_bot_notice};
pub use dispatch::{Sending, spawn_dispatcher};
pub use expiry::{Expiring, warn_expiring};
pub use model::{
    Channel, ChannelFields, ChannelKind, CheckNotifications, CheckSettings, CheckState, Delivery,
    DeliveryCursor, DeliveryReason, ExpiryMark, ExpirySubject, InstallationSettings, NewOutbox,
    NotificationKind, Observation, Outbox, OutboxId,
};
pub use observe::{adopt_defaults, for_checks, observe};
pub use reminder::{Queued, RANDOM_TOPIC_MIN, Reminder, channels_exist, queue_reminder};
pub(crate) use store::{
    FixtureDestination, Notice, ThresholdFixtureIntent, enqueue_threshold_fixture,
    lock_reviewed_destinations,
};

/// How many days of delivery partitions exist ahead of today (DB-004).
const DAYS_AHEAD: i32 = 7;

/// How long a finished outbox row stays before clean-up (K2).
const OUTBOX_KEPT: TimeDelta = TimeDelta::days(7);

/// Messages hold no SQL and no input value.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("database error")]
    Database(sqlx::Error),
    #[error("a channel with this name already exists")]
    NameTaken,
    #[error("the channel does not exist")]
    UnknownChannel,
    #[error("the check does not exist")]
    UnknownCheck,
    /// A stored row holds a value this version does not know.
    #[error("a stored notification row cannot be read")]
    Unreadable,
    #[error("the channel secrets cannot be sealed or opened")]
    Credentials(#[from] credentials::Error),
    /// Sealed channel secrets were given for another kind, target or header names than the
    /// stored settings name, so they are not sent there (SEC-005).
    #[error("the channel secrets were sealed for another target")]
    SecretsUnbound,
}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        match error
            .as_database_error()
            .and_then(|database| database.constraint())
        {
            Some("channels_name_key") => Self::NameTaken,
            Some("check_channels_channel_id_fkey") => Self::UnknownChannel,
            Some("check_channels_check_id_fkey" | "check_settings_check_id_fkey") => {
                Self::UnknownCheck
            }
            _ => Self::Database(error),
        }
    }
}

impl Error {
    /// For the process log: what failed, as a fixed word, never the source text (LOG-007).
    #[must_use]
    pub const fn fault(&self) -> &'static str {
        match self {
            Self::Database(_) => "database",
            Self::NameTaken => "name_taken",
            Self::UnknownChannel => "unknown_channel",
            Self::UnknownCheck => "unknown_check",
            Self::Unreadable => "unreadable",
            Self::Credentials(_) => "credentials",
            Self::SecretsUnbound => "secrets_unbound",
        }
    }
}

/// Creates the delivery partitions of today (UTC) and the next 7 days (DB-004).
///
/// # Errors
/// `Database` when a query fails, for instance when `now` is later than the database clock by
/// more than the partition window allows.
pub async fn create_partitions_ahead(db: &PgPool, now: DateTime<Utc>) -> Result<(), Error> {
    let today = now.duration_trunc(TimeDelta::days(1)).unwrap_or(now);
    store::create_days_ahead(db, today, DAYS_AHEAD).await
}

/// Drops the delivery partitions older than `keep` days before `now` (the `retention` period of
/// deliveries, D-25), and returns their names. `now` is held to the database clock, and the
/// database refuses to drop a partition less than 7 days old.
///
/// # Errors
/// `Database` when a query fails or the database refuses the cutoff.
pub async fn drop_expired_deliveries(
    db: &PgPool,
    now: DateTime<Utc>,
    keep: Days,
) -> Result<Vec<String>, Error> {
    let now = now.min(store::database_now(db).await?);
    let cutoff = now
        .date_naive()
        .checked_sub_days(keep)
        .unwrap_or(NaiveDate::MIN);
    store::drop_days_before(db, cutoff, now).await
}

/// The daily delivery upkeep (D-25, K2): creates the partitions ahead, drops the expired ones
/// (`deliveries_keep` days) and deletes the outbox rows finished more than 7 days ago.
///
/// # Errors
/// `Database` when a query fails or the database refuses the cutoff.
pub async fn keep_deliveries(
    db: &PgPool,
    now: DateTime<Utc>,
    deliveries_keep: Days,
) -> Result<(), Error> {
    create_partitions_ahead(db, now).await?;
    drop_expired_deliveries(db, now, deliveries_keep).await?;
    delete_finished_outbox(db, now).await?;
    Ok(())
}

/// Deletes the outbox rows sent or given up more than 7 days before `now`; returns how many
/// (K2).
///
/// # Errors
/// `Database` when the query fails.
pub async fn delete_finished_outbox(db: &PgPool, now: DateTime<Utc>) -> Result<u64, Error> {
    store::delete_finished_before(db, now - OUTBOX_KEPT).await
}
