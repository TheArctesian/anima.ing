//! `Query.devices` (API-006): a status filter or order joins the checks domain in memory, with no
//! cap; that is fine at Phase 1 scale, and the SQL join across domains is deferred (issue #1).
//! What the order read, and each field of the page that a loader owns, is read ahead (`priming`).

use std::{collections::HashMap, sync::Arc};

use async_graphql::{Context, Result};
use chrono::{DateTime, Utc};

use super::{
    priming::{Earlier, prime},
    ranking::{self, Readings},
};
use crate::{
    api_errors::{internal, pool, schema_dependency},
    clock::Clock,
    fleet::{
        checks::{self, Shown, UptimeWindow},
        devices::{
            graphql::{
                connection::DeviceConnection,
                error::to_graphql,
                filter::{DeviceSort, ListArgs},
            },
            model::Device,
            store,
        },
    },
    ids::{CheckId, DeviceId},
    status::Status,
};

/// The window UPTIME orders by.
const SORT_WINDOW: UptimeWindow = UptimeWindow::Day;

pub(in crate::fleet::devices::graphql) async fn list(
    ctx: &Context<'_>,
    sort: DeviceSort,
    args: ListArgs,
) -> Result<DeviceConnection> {
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    if sort == DeviceSort::Name && args.statuses.is_empty() {
        return by_name(ctx, args, now).await;
    }
    let devices = store::filtered(pool(ctx)?, &args.filter)
        .await
        .map_err(to_graphql)?;
    let (readings, checks) = read(ctx, (sort, &args), &devices, now).await?;
    let arranged = ranking::arrange(devices, sort, &readings, &args.statuses);
    let total = arranged.len();
    let (shown, has_next) = ranking::page(arranged, sort, args.after.as_ref(), args.size);
    let page: Vec<Device> = shown.iter().map(|(_, device)| device.clone()).collect();
    let earlier = Earlier {
        shown: checks.map(|checks| Shown {
            devices: readings.statuses,
            checks,
        }),
        uptimes: (sort == DeviceSort::Uptime).then_some((SORT_WINDOW, readings.uptimes)),
    };
    prime(ctx, &page, earlier, now).await?;
    Ok(DeviceConnection::with_cursors(shown, has_next, total))
}

async fn by_name(
    ctx: &Context<'_>,
    args: ListArgs,
    now: DateTime<Utc>,
) -> Result<DeviceConnection> {
    let after = args.after.as_ref().map(|at| at.name.as_str());
    let page = store::list(pool(ctx)?, &args.filter, args.size, after)
        .await
        .map_err(to_graphql)?;
    prime(ctx, &page.devices, Earlier::default(), now).await?;
    let total = usize::try_from(page.total).unwrap_or(0);
    Ok(DeviceConnection::new(
        page.devices,
        page.has_next_page,
        total,
    ))
}

/// The statuses and uptimes the filter and the order need, each in one call; with the statuses,
/// the status of each check, for the page.
async fn read(
    ctx: &Context<'_>,
    (sort, args): (DeviceSort, &ListArgs),
    devices: &[Device],
    now: DateTime<Utc>,
) -> Result<(Readings, Option<HashMap<DeviceId, Vec<(CheckId, Status)>>>)> {
    let db = pool(ctx)?;
    let ids: Vec<DeviceId> = devices.iter().map(|device| device.id).collect();
    let (statuses, checks) = if sort == DeviceSort::Status || !args.statuses.is_empty() {
        let shown = checks::shown(db, &ids, devices, now)
            .await
            .map_err(internal)?;
        (shown.devices, Some(shown.checks))
    } else {
        (HashMap::default(), None)
    };
    let uptimes = if sort == DeviceSort::Uptime {
        checks::uptimes(db, &ids, SORT_WINDOW, now)
            .await
            .map_err(internal)?
    } else {
        HashMap::default()
    };
    Ok((Readings { statuses, uptimes }, checks))
}
