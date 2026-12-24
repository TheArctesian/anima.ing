//! The update check of a daemon that can update itself (R-908 item 1; ROL-031, ROL-050). The hub
//! makes it, reports it and removes it; the operator does not make it. It is Down when the daemon
//! rolled back or a rollout stopped at its machine, and Up at its next passed update or when the
//! operator continues. Its observations notify as those of each other check.

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::own::{self, OwnReport};
use crate::{
    fleet::{
        checks::{Error, config::CheckConfig, store},
        events::Bus,
    },
    ids::{CheckId, DeviceId},
};

/// The name of the update check on its device.
pub const NAME: &str = "Daemon update";

/// The constraint that keeps one update check for each device (migration 0327).
const ONE_UPDATE: &str = "checks_one_update";

/// Makes the update check of `device` when `updates_itself` and it has none, and removes it when
/// the daemon no longer updates itself. A check made at the same moment by a different push wins.
///
/// # Errors
/// `Database` when a query fails; `Validation` (`name`) when an other check of the device has the
/// name of the update check.
pub async fn keep(db: &PgPool, device: DeviceId, updates_itself: bool) -> Result<(), Error> {
    let mut conn = db.acquire().await?;
    if !updates_itself {
        return store::remove_update_check(&mut conn, device).await;
    }
    if store::update_check(&mut conn, device).await?.is_some() {
        return Ok(());
    }
    let mut settings = store::read_defaults(&mut *conn).await?.settings();
    // One Down report is Down: the daemon already tried its update (CHK-002).
    settings.retries = 0;
    let row = store::Insert {
        device,
        parent: None,
        name: NAME,
        config: &CheckConfig::Update,
        settings,
        push_token: None,
        sealed: None,
    };
    match store::insert(&mut conn, CheckId::from(Uuid::now_v7()), row).await {
        Ok(_) => Ok(()),
        Err(Error::Database(error)) if constraint(&error) == Some(ONE_UPDATE) => Ok(()),
        Err(error) => Err(error),
    }
}

fn constraint(error: &sqlx::Error) -> Option<&str> {
    error
        .as_database_error()
        .and_then(|found| found.constraint())
}

/// Reports the update check of `device`; nothing when the device has none.
///
/// # Errors
/// `Database`, `Devices` or `Maintenance` when a read or the write fails.
pub async fn report(
    (db, bus): (&PgPool, &Bus),
    device: DeviceId,
    report: OwnReport,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let found = {
        let mut conn = db.acquire().await?;
        store::update_check(&mut conn, device).await?
    };
    if let Some(check) = found {
        own::report((db, bus), check, report, now).await?;
    }
    Ok(())
}
