//! K1 `SessionQuality` (RA-067, CMD-043, MCP-057): the numbers that the hub heard, and the
//! path to the device, of the link (LNK-006) or of the VPN (VPN-005).

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::{net::IpAddr, sync::Arc};

use async_graphql::{Context, Enum, Object, Result};

use crate::{
    api_errors::schema_dependency,
    fleet::{
        devices,
        sessions::{LiveQuality, QualityNumbers, Session},
    },
    ids::{DeviceId, SiteId},
};

/// How the hub reaches the device of a remote display session (RA-067).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum SessionPath {
    Direct,
    /// Through a relay of the link or of the VPN, or a peer relay of the VPN.
    Relayed,
}

/// Which network carries a session from the hub to its device (TRL-005).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum SessionNetwork {
    /// The device link (HMD-048).
    Link,
    /// The VPN (VPN-005).
    Vpn,
}

/// The path, its network and the relay of a relayed path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub path: SessionPath,
    pub network: SessionNetwork,
    /// From the link or the VPN; only for a relayed path.
    pub relay: Option<String>,
}

/// Where the path of a live session comes from: the link and the VPN, which this domain does not
/// import. The schema's wiring gives it as `Arc<dyn SessionPaths>`; without it the path is not known.
#[async_trait::async_trait]
pub trait SessionPaths: Send + Sync {
    /// The path to the device at `address` on the link; `None` when the link does not know it.
    async fn through_link(&self, address: IpAddr) -> Option<Route>;
    /// The path to `device` on the VPN: its own node first, else the router of its `site`.
    fn through_vpn(&self, device: DeviceId, site: Option<SiteId>) -> Option<Route>;
}

pub struct SessionQuality {
    numbers: QualityNumbers,
    route: Option<Route>,
    /// `None` for an ended session.
    direct: Option<bool>,
}

#[Object]
impl SessionQuality {
    async fn hub_round_trip_ms(&self) -> Option<f64> {
        self.numbers.hub_round_trip_ms
    }

    async fn gateway_round_trip_ms(&self) -> Option<f64> {
        self.numbers.gateway_round_trip_ms
    }

    async fn processing_lag_ms(&self) -> Option<f64> {
        self.numbers.processing_lag_ms
    }

    /// The link gives no latency for each device yet (LNK-019), so this is null.
    async fn device_round_trip_ms(&self) -> Option<f64> {
        None
    }

    async fn frames_per_second(&self) -> Option<f64> {
        self.numbers.frames_per_second
    }

    async fn dropped_frames_per_second(&self) -> Option<f64> {
        self.numbers.dropped_frames_per_second
    }

    async fn bytes_per_second(&self) -> Option<f64> {
        self.numbers.bytes_per_second
    }

    async fn path(&self) -> Option<SessionPath> {
        self.route.as_ref().map(|route| route.path)
    }

    async fn network(&self) -> Option<SessionNetwork> {
        self.route.as_ref().map(|route| route.network)
    }

    async fn relay(&self) -> Option<&str> {
        self.route.as_ref()?.relay.as_deref()
    }

    /// Whether the session goes directly between the client and its device (DRS-008, K4 Section 15.4).
    async fn direct(&self) -> Option<bool> {
        self.direct
    }

    async fn reports(&self) -> i32 {
        i32::try_from(self.numbers.reports).unwrap_or(i32::MAX)
    }
}

/// An ended session gives its summary with no path; a live one its newest numbers and its path now.
pub(super) async fn of(ctx: &Context<'_>, session: &Session) -> Result<Option<SessionQuality>> {
    if !session.is_live() {
        return Ok(session.summary.map(|numbers| SessionQuality {
            numbers,
            route: None,
            direct: None,
        }));
    }
    let live = schema_dependency::<crate::fleet::sessions::Live>(ctx)?;
    let Some(LiveQuality {
        numbers,
        link,
        direct,
    }) = live.quality(session.id)
    else {
        return Ok(None);
    };
    let route = match ctx.data_opt::<Arc<dyn SessionPaths>>() {
        // The client takes this way only over a direct path (K4 Section 15.1).
        _ if direct => Some(Route {
            path: SessionPath::Direct,
            network: SessionNetwork::Link,
            relay: None,
        }),
        Some(paths) => route(ctx, paths.as_ref(), link, session.device).await,
        None => None,
    };
    Ok(Some(SessionQuality {
        numbers,
        route,
        direct: Some(direct),
    }))
}

async fn route(
    ctx: &Context<'_>,
    paths: &dyn SessionPaths,
    link: Option<IpAddr>,
    device: Option<DeviceId>,
) -> Option<Route> {
    match (link, device) {
        (Some(address), _) => paths.through_link(address).await,
        (None, Some(device)) => {
            let db = ctx.data_opt::<sqlx::PgPool>()?;
            let site = devices::get(db, device).await.ok().map(|found| found.site);
            paths.through_vpn(device, site)
        }
        (None, None) => None,
    }
}
