//! One exposition's values, read once and rendered without further reads (INT-001).

use std::{net::IpAddr, sync::Arc};

use futures_util::future::BoxFuture;

use crate::{
    fleet::checks::{UptimeWindow, config::CheckType},
    ids::{CheckId, DeviceId, SiteId},
    status::Status,
};

/// The fixed `window` label values of `anima_check_uptime_ratio` (D-24); [`CheckSample::uptime`] follows this order.
pub(super) const WINDOWS: [(UptimeWindow, &str); 3] = [
    (UptimeWindow::Day, "1d"),
    (UptimeWindow::Week, "7d"),
    (UptimeWindow::Month, "30d"),
];

/// Only values that rarely change (INT-002).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DeviceLabels {
    pub(super) id: DeviceId,
    pub(super) name: String,
    pub(super) site: SiteId,
}

/// One device and the status it shows (CHK-004).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DeviceSample {
    pub(super) device: DeviceLabels,
    pub(super) status: Status,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct CheckSample {
    pub(super) id: CheckId,
    pub(super) name: String,
    pub(super) kind: CheckType,
    pub(super) device: DeviceLabels,
    /// Pause, groups and maintenance applied, as `Check.status`.
    pub(super) status: Status,
    pub(super) response_time_ms: Option<u32>,
    pub(super) uptime: [Option<f64>; 3],
    /// As `Check.certificateDaysLeft`.
    pub(super) certificate_days_left: Option<i32>,
    pub(super) domain_days_left: Option<i32>,
}

/// How a link address reaches the hub now, as the hub link says (LNK-006).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountedPath {
    None,
    Direct,
    Relayed,
}

/// What the hub link counts of one link address (LNK-019).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkCount {
    pub address: IpAddr,
    pub path: CountedPath,
    /// The bytes from the hub since the hub link started; `None` for an older link.
    pub sent: Option<u64>,
    /// The bytes to the hub since the hub link started; `None` for an older link.
    pub received: Option<u64>,
}

/// Reads the counts of the hub link at each build of the exposition. The wiring gives it, because
/// the checks do not read the link; an error is a fixed fault word (LOG-007).
pub type LinkCounts =
    Arc<dyn Fn() -> BoxFuture<'static, Result<Vec<LinkCount>, &'static str>> + Send + Sync>;

/// One device of the hub that is on the link, with what the link counts of it (LNK-019).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LinkSample {
    pub(super) device: DeviceLabels,
    pub(super) path: CountedPath,
    pub(super) sent: Option<u64>,
    pub(super) received: Option<u64>,
}

/// In the order the exposition lists them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Snapshot {
    pub(super) checks: Vec<CheckSample>,
    pub(super) devices: Vec<DeviceSample>,
    /// Empty when the hub has no link or the link cannot be read now.
    pub(super) links: Vec<LinkSample>,
}
