//! A fixed number of queries per level of a nested selection, however many checks (API-005).
//! No loader caches, so one instance serves every request.

use std::{collections::HashMap, sync::Arc};

use async_graphql::{
    Context, ID, Lookahead, Value,
    dataloader::{DataLoader, Loader},
};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::heartbeat::RecentBeat;
use crate::{
    clock::Clock,
    fleet::{
        checks::{Error, Heartbeat, UptimeWindow, from_devices, status, store, uptime},
        devices, maintenance,
        notifications::{self, CheckNotifications},
    },
    ids::{CheckId, DeviceId},
    schema::primed,
    status::Status,
};

use super::heartbeat::{FIRST_PAGE, paging};

/// The status each check shows, with pause, groups, maintenance and the device's manual flag
/// applied: the rules of `device_status`, for many checks at once (CHK-004, CHK-006).
pub struct CheckStatuses {
    db: PgPool,
    clock: Arc<dyn Clock>,
}

impl Loader<CheckId> for CheckStatuses {
    type Value = Status;
    type Error = Arc<Error>;

    async fn load(&self, keys: &[CheckId]) -> Result<HashMap<CheckId, Status>, Self::Error> {
        let now = self.clock.now();
        let owners = store::devices_of(&self.db, keys).await.map_err(Arc::new)?;
        let mut requested: Vec<DeviceId> = Vec::new();
        for (_, device) in &owners {
            if !requested.contains(device) {
                requested.push(*device);
            }
        }
        let standings = store::standings(&self.db, &requested)
            .await
            .map_err(Arc::new)?;
        let known = devices::list(&self.db)
            .await
            .map_err(|e| Arc::new(from_devices(e)))?;
        let active = maintenance::active_targets(&self.db, now)
            .await
            .map_err(|e| Arc::new(Error::Maintenance(e)))?;
        let shown: HashMap<CheckId, Status> = status::of_checks(&standings, &known, &active)
            .into_values()
            .flatten()
            .collect();
        Ok(owners
            .into_iter()
            .filter_map(|(check, _)| shown.get(&check).map(|status| (check, *status)))
            .collect())
    }
}

/// The newest heartbeat of each check that has one.
pub struct LastHeartbeats(PgPool);

impl Loader<CheckId> for LastHeartbeats {
    type Value = Heartbeat;
    type Error = Arc<Error>;

    async fn load(&self, keys: &[CheckId]) -> Result<HashMap<CheckId, Heartbeat>, Self::Error> {
        let latest = store::latest_heartbeats(&self.0, keys)
            .await
            .map_err(Arc::new)?;
        Ok(latest.into_iter().collect())
    }
}

/// A page of heartbeats: how many, and the instant they must be before.
pub type PageKey = (CheckId, u32, Option<DateTime<Utc>>);

/// Pages of heartbeats, newest first. Keys with the same size and cursor are loaded together,
/// so a page for many checks costs one statement.
pub struct HeartbeatPages(PgPool);

impl Loader<PageKey> for HeartbeatPages {
    type Value = Vec<Heartbeat>;
    type Error = Arc<Error>;

    async fn load(
        &self,
        keys: &[PageKey],
    ) -> Result<HashMap<PageKey, Vec<Heartbeat>>, Self::Error> {
        let mut shapes: Vec<(u32, Option<DateTime<Utc>>)> = Vec::new();
        for (_, limit, before) in keys {
            if !shapes.contains(&(*limit, *before)) {
                shapes.push((*limit, *before));
            }
        }
        let mut pages: HashMap<PageKey, Vec<Heartbeat>> = HashMap::new();
        for (limit, before) in shapes {
            let checks: Vec<CheckId> = keys
                .iter()
                .filter(|key| key.1 == limit && key.2 == before)
                .map(|key| key.0)
                .collect();
            let rows = store::heartbeat_pages(&self.0, &checks, before, i64::from(limit))
                .await
                .map_err(Arc::new)?;
            for (check, heartbeat) in rows {
                pages
                    .entry((check, limit, before))
                    .or_default()
                    .push(heartbeat);
            }
        }
        Ok(pages)
    }
}

/// The newest beats of each device over all its checks, keyed by device and count. Keys with the
/// same count are loaded together, so the bars of a page of devices cost one statement.
pub struct RecentBeats(PgPool);

impl Loader<(DeviceId, u32)> for RecentBeats {
    type Value = Vec<RecentBeat>;
    type Error = Arc<Error>;

    async fn load(
        &self,
        keys: &[(DeviceId, u32)],
    ) -> Result<HashMap<(DeviceId, u32), Vec<RecentBeat>>, Self::Error> {
        let mut limits: Vec<u32> = keys.iter().map(|(_, limit)| *limit).collect();
        limits.sort_unstable();
        limits.dedup();
        let mut bars: HashMap<(DeviceId, u32), Vec<RecentBeat>> = HashMap::new();
        for limit in limits {
            let devices: Vec<DeviceId> = keys
                .iter()
                .filter(|(_, wanted)| *wanted == limit)
                .map(|(device, _)| *device)
                .collect();
            let rows = store::recent_beats(&self.0, &devices, i64::from(limit))
                .await
                .map_err(Arc::new)?;
            for (device, check, beat) in rows {
                bars.entry((device, limit)).or_default().push(RecentBeat {
                    check_id: ID(check.to_string()),
                    beat,
                });
            }
        }
        Ok(bars)
    }
}

/// Reads ahead, in one call of [`HeartbeatPages`], the first page that `field` (a selection of
/// `Check.heartbeats`) asks for each of `checks`; a page after a cursor, or a page size out of
/// range, loads as before (API-005).
///
/// # Errors
/// When the schema has no loader of heartbeats.
pub async fn warm_heartbeats(
    ctx: &Context<'_>,
    field: &Lookahead<'_>,
    checks: &[CheckId],
) -> async_graphql::Result<()> {
    if !field.exists() || primed::argument(field, "after").is_some_and(|after| after != Value::Null)
    {
        return Ok(());
    }
    let first = match primed::argument(field, "first") {
        None | Some(Value::Null) => Some(FIRST_PAGE),
        Some(Value::Number(number)) => number.as_i64().and_then(|n| i32::try_from(n).ok()),
        Some(_) => None,
    };
    let Some(Ok((size, before))) = first.map(|first| paging(first, None)) else {
        return Ok(());
    };
    let limit = u32::try_from(size + 1).unwrap_or(u32::MAX);
    let keys = checks.iter().map(|check| (*check, limit, before));
    primed::warm::<HeartbeatPages, _>(ctx, keys).await
}

/// The uptime of each check over a window, from the aggregate tables; a check with no counted
/// beats is absent (CHK-011).
pub struct CheckUptimes {
    db: PgPool,
    clock: Arc<dyn Clock>,
}

impl Loader<(CheckId, UptimeWindow)> for CheckUptimes {
    type Value = f64;
    type Error = Arc<Error>;

    async fn load(
        &self,
        keys: &[(CheckId, UptimeWindow)],
    ) -> Result<HashMap<(CheckId, UptimeWindow), f64>, Self::Error> {
        let now = self.clock.now();
        let mut windows: Vec<UptimeWindow> = Vec::new();
        for (_, window) in keys {
            if !windows.contains(window) {
                windows.push(*window);
            }
        }
        let mut ratios = HashMap::new();
        for window in windows {
            let checks: Vec<CheckId> = keys
                .iter()
                .filter(|(_, wanted)| *wanted == window)
                .map(|(check, _)| *check)
                .collect();
            let span = (window.start(now), now);
            let tallies = store::check_tallies(&self.db, &checks, window.resolution(), span)
                .await
                .map_err(Arc::new)?;
            for (check, tally) in tallies {
                if let Some(ratio) = uptime::ratio(tally) {
                    ratios.insert((check, window), ratio);
                }
            }
        }
        Ok(ratios)
    }
}

/// The channels each check notifies and its resend setting, through the notifications face
/// (NOT-003). Every key gets a value; a check with no choices notifies no channel.
pub struct NotificationChoices(PgPool);

impl Loader<CheckId> for NotificationChoices {
    type Value = CheckNotifications;
    type Error = Arc<notifications::Error>;

    async fn load(
        &self,
        keys: &[CheckId],
    ) -> Result<HashMap<CheckId, CheckNotifications>, Self::Error> {
        notifications::for_checks(&self.0, keys)
            .await
            .map_err(Arc::new)
    }
}

/// The loader behind `Check.status`: a few queries per batch of check ids, however many.
#[must_use]
pub fn check_status_loader(pool: PgPool, clock: Arc<dyn Clock>) -> DataLoader<CheckStatuses> {
    DataLoader::new(CheckStatuses { db: pool, clock }, tokio::spawn)
}

/// The loader behind `Check.lastHeartbeat`: one query per batch of check ids.
#[must_use]
pub fn last_heartbeat_loader(pool: PgPool) -> DataLoader<LastHeartbeats> {
    DataLoader::new(LastHeartbeats(pool), tokio::spawn)
}

/// The loader behind `Check.heartbeats`: one statement per page size and cursor per batch.
#[must_use]
pub fn heartbeats_loader(pool: PgPool) -> DataLoader<HeartbeatPages> {
    DataLoader::new(HeartbeatPages(pool), tokio::spawn)
}

/// The loader behind `Device.recentBeats`: one statement per count per batch of device ids.
#[must_use]
pub fn recent_beats_loader(pool: PgPool) -> DataLoader<RecentBeats> {
    DataLoader::new(RecentBeats(pool), tokio::spawn)
}

/// The loader behind `Check.uptime`: one query per window per batch of check ids.
#[must_use]
pub fn check_uptime_loader(pool: PgPool, clock: Arc<dyn Clock>) -> DataLoader<CheckUptimes> {
    DataLoader::new(CheckUptimes { db: pool, clock }, tokio::spawn)
}

/// The loader behind `Check.notifications`: three queries per batch of check ids.
#[must_use]
pub fn check_notifications_loader(pool: PgPool) -> DataLoader<NotificationChoices> {
    DataLoader::new(NotificationChoices(pool), tokio::spawn)
}
