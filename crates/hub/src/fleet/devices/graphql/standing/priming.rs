//! What `Query.devices` reads ahead for the fields of its page: one call of each loader for the
//! whole page, with no batch window, in place of one batch for each window that the resolvers
//! fill (API-005). The status of the page is judged once, from what the order already read
//! (CHK-004). The loaders stay the owners: a field that this file does not read ahead loads as
//! before.

use std::{collections::HashMap, hash::RandomState, sync::Arc};

use async_graphql::{Context, InputType, Lookahead, Result};
use chrono::{DateTime, Utc};

use super::{
    interfaces::WebInterfacesOf,
    loaders::{ChecksOf, ResolvedIpOf, StatusOf, UptimeOf},
    metrics::{BatteriesOf, ReadingsOf},
};
use crate::{
    api_errors::pool,
    fleet::{
        checks::{
            self, Shown, UptimeWindow,
            graphql::{CheckStatuses, warm_heartbeats},
        },
        devices::{SitesById, model::Device},
        trust::graphql::{HostKeysByDevice, ServerCertificatesByDevice, VncCertificateKey},
    },
    ids::{CheckId, DeviceId},
    schema::primed,
};

/// What the order of the list already read, for all the devices it ranked.
#[derive(Default)]
pub(super) struct Earlier {
    pub(super) shown: Option<Shown>,
    pub(super) uptimes: Option<(UptimeWindow, HashMap<DeviceId, f64>)>,
}

/// Reads ahead each field of `page` that the query selects and a loader owns.
pub(super) async fn prime(
    ctx: &Context<'_>,
    page: &[Device],
    earlier: Earlier,
    now: DateTime<Utc>,
) -> Result<()> {
    if !primed::is_fillable(ctx) {
        return Ok(());
    }
    let node = ctx.look_ahead().field("edges").field("node");
    let wanted = |field: &str| node.field(field).exists();
    let all = |wanted: bool| page.iter().filter(move |_| wanted).map(|device| device.id);
    let sites = page
        .iter()
        .filter(|_| wanted("site"))
        .map(|device| device.site);
    let resolved = page.iter().filter(|d| wanted("ip") && d.ip.is_none());
    let vnc = page
        .iter()
        .filter(|d| wanted("accessWarnings") && d.vnc.enabled);
    let host_keys = all(node.field("ssh").field("hostKey").exists());
    let uptime = node.field("uptime");
    tokio::try_join!(
        primed::warm::<SitesById, _>(ctx, sites),
        primed::warm::<ResolvedIpOf, _>(ctx, resolved.map(|device| device.id)),
        primed::warm::<ReadingsOf, _>(ctx, all(wanted("readings"))),
        primed::warm::<BatteriesOf, _>(ctx, all(wanted("batteries"))),
        primed::warm::<WebInterfacesOf, _>(ctx, all(wanted("webInterfaces"))),
        primed::warm::<HostKeysByDevice, _>(ctx, host_keys),
        primed::warm::<ServerCertificatesByDevice, _>(ctx, vnc.map(|d| VncCertificateKey(d.id))),
        prime_uptime(ctx, &uptime, page, earlier.uptimes),
        prime_checks(ctx, &node, (page, now), earlier.shown),
    )?;
    Ok(())
}

/// The uptime over the window the query asks, from the order when it read the same window.
async fn prime_uptime(
    ctx: &Context<'_>,
    field: &Lookahead<'_>,
    page: &[Device],
    earlier: Option<(UptimeWindow, HashMap<DeviceId, f64>)>,
) -> Result<()> {
    let Some(window) =
        primed::argument(field, "window").and_then(|value| UptimeWindow::parse(Some(value)).ok())
    else {
        return Ok(());
    };
    let keys: Vec<(DeviceId, UptimeWindow)> = page.iter().map(|d| (d.id, window)).collect();
    match earlier {
        Some((computed, ratios)) if computed == window => {
            let keyed = ratios.into_iter().map(|(id, ratio)| ((id, window), ratio));
            primed::store::<UptimeOf, _, RandomState>(ctx, &keys, Ok(keyed.collect()));
            Ok(())
        }
        _ => primed::warm::<UptimeOf, _>(ctx, keys).await,
    }
}

/// The status of each device and of each of its checks, judged once, then the checks and their
/// first page of heartbeats.
async fn prime_checks(
    ctx: &Context<'_>,
    node: &Lookahead<'_>,
    (page, now): (&[Device], DateTime<Utc>),
    earlier: Option<Shown>,
) -> Result<()> {
    let ids: Vec<DeviceId> = page.iter().map(|device| device.id).collect();
    let checks = node.field("checks");
    if node.field("status").exists() || checks.field("status").exists() {
        let shown = match earlier {
            Some(shown) => Ok(shown),
            None => checks::shown(pool(ctx)?, &ids, page, now)
                .await
                .map_err(Arc::new),
        };
        match shown {
            Ok(Shown {
                devices,
                checks: of_checks,
            }) => {
                primed::store::<StatusOf, _, _>(ctx, &ids, Ok(devices));
                let shown: HashMap<CheckId, _> = ids
                    .iter()
                    .filter_map(|id| of_checks.get(id))
                    .flatten()
                    .copied()
                    .collect();
                let keys: Vec<CheckId> = shown.keys().copied().collect();
                primed::store::<CheckStatuses, _, _>(ctx, &keys, Ok(shown));
            }
            Err(error) => primed::store::<StatusOf, _, RandomState>(ctx, &ids, Err(error)),
        }
    }
    if !checks.exists() {
        return Ok(());
    }
    let read = primed::read::<ChecksOf, _>(ctx, &ids).await?;
    let check_ids: Vec<CheckId> = read.as_ref().map_or_else(
        |_| Vec::new(),
        |found| found.values().flatten().map(|check| check.id).collect(),
    );
    primed::store::<ChecksOf, _, _>(ctx, &ids, read);
    warm_heartbeats(ctx, &checks.field("heartbeats"), &check_ids).await
}
