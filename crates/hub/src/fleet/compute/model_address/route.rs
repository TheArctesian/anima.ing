//! Routing from the hub's validated local-copy and model-report records.

use async_graphql::{ID, SimpleObject};
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::WorkType;
use sqlx::PgPool;

use super::catalog::{Error, ModelAddressNode, load_name};
use crate::{
    fleet::{
        compute::{
            copies::{
                self, CopyState, Listed,
                loads::{self, Load, LoadState},
            },
            library::{self, Model},
            policy,
        },
        devices::{self, Device},
    },
    ids::DeviceId,
    work::jobs,
};

const MAX_REPORT_AGE: TimeDelta = TimeDelta::seconds(60);

#[derive(SimpleObject)]
pub struct ModelAddressResolved {
    model: String,
    tag: String,
    copy: ID,
}

#[derive(Default, SimpleObject)]
pub struct ModelAddressRoute {
    copy: Option<ID>,
    node: Option<ModelAddressNode>,
    server: Option<ID>,
    load: Option<&'static str>,
    choice: Option<&'static str>,
    code: Option<&'static str>,
    retry_after: Option<i32>,
    resolved: Option<ModelAddressResolved>,
}

impl ModelAddressRoute {
    fn refused(code: &'static str) -> Self {
        Self {
            code: Some(code),
            ..Self::default()
        }
    }

    fn found(node: &Device, copy: &copies::Copy, load: &Load, named: bool) -> Self {
        Self {
            copy: Some(ID(copy.id.to_string())),
            resolved: Some(ModelAddressResolved {
                model: copy.model.clone(),
                tag: copy.tag.clone(),
                copy: ID(copy.id.to_string()),
            }),
            node: Some(node.into()),
            server: Some(ID(load.server.to_string())),
            load: Some(load_name(load)),
            choice: Some(match (named, load.state) {
                (true, _) => "named",
                (_, LoadState::Ready | LoadState::Active) => "loaded",
                _ => "most_free_memory",
            }),
            ..Self::default()
        }
    }
}

pub(super) async fn route(
    db: &PgPool,
    device: DeviceId,
    (address, requested, wait): (&str, Option<&str>, i32),
    now: DateTime<Utc>,
) -> Result<ModelAddressRoute, Error> {
    use ModelAddressRoute as Route;
    if !(0..=900).contains(&wait) {
        return Ok(Route::refused("wait_refused"));
    }
    let nodes = devices::list(db).await?;
    let Some(local) = nodes.iter().find(|node| node.id == device) else {
        return Ok(Route::refused("node_unknown"));
    };
    if let Some(requested) = requested {
        match find_node(&nodes, requested) {
            Ok(node) if node.id == device => {}
            Ok(_) => return Ok(Route::refused("node_remote")),
            Err(code) => return Ok(Route::refused(code)),
        }
    }

    let models = library::list(db).await?;
    let Some((model, tag)) = resolve(&models, address) else {
        return Ok(Route::refused("model_unknown"));
    };
    let copies: Vec<_> = copies::list(db)
        .await?
        .into_iter()
        .filter(|one| {
            let copy = &one.copy;
            copy.device == device
                && copy.model == model.name
                && model.variants.iter().any(|variant| variant.tag == copy.tag)
                && tag.is_none_or(|tag| copy.tag == tag)
                && one.status.state == CopyState::Validated
        })
        .collect();
    if copies.is_empty() {
        return Ok(Route::refused("no_validated_copy"));
    }

    if !has_fresh_report(db, device, now).await? {
        return Ok(Route::refused("node_off"));
    }
    if local.maintenance
        || policy::statuses(db, &[device], now)
            .await?
            .first()
            .is_none_or(|status| status.verdict.is_err())
    {
        return Ok(Route::refused("policy_stops"));
    }
    let loads = loads::by_copy(db).await?;
    let best = copies
        .iter()
        .filter_map(|one| {
            let load = loads.get(&(device, one.copy.id))?;
            (is_fresh(now, load.read_at) && load.state != LoadState::Unloading)
                .then_some((one, load))
        })
        .max_by_key(|(copy, load)| load_priority(copy, load));
    // An unloaded copy has no route in this first slice, which never commands a node.
    Ok(best.map_or_else(
        || Route::refused("load_failed"),
        |(copy, load)| Route::found(local, &copy.copy, load, requested.is_some()),
    ))
}

async fn has_fresh_report(
    db: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let mut conn = db.acquire().await?;
    let reports = jobs::newest_done(&mut conn, WorkType::ModelReport).await?;
    Ok(reports.iter().any(|job| {
        job.asked.machine == Some(device) && job.ended_at.is_some_and(|at| is_fresh(now, at))
    }))
}

fn is_fresh(now: DateTime<Utc>, read_at: DateTime<Utc>) -> bool {
    now.signed_duration_since(read_at) <= MAX_REPORT_AGE
}

fn load_priority<'a>(copy: &'a Listed, load: &Load) -> (bool, u64, &'a str) {
    (
        matches!(load.state, LoadState::Ready | LoadState::Active),
        copy.copy.size_bytes,
        copy.copy.tag.as_str(),
    )
}

fn resolve<'a, 'b>(models: &'a [Model], address: &'b str) -> Option<(&'a Model, Option<&'b str>)> {
    let Some((name, tag)) = address.split_once(':') else {
        return models
            .iter()
            .find(|model| {
                model.name == address || model.aliases.iter().any(|alias| alias == address)
            })
            .map(|model| (model, None));
    };
    models
        .iter()
        .find(|model| model.name == name && model.variants.iter().any(|variant| variant.tag == tag))
        .map(|model| (model, Some(tag)))
}

fn find_node<'a>(devices: &'a [Device], name: &str) -> Result<&'a Device, &'static str> {
    if let Ok(id) = name.parse::<DeviceId>()
        && let Some(node) = devices.iter().find(|node| node.id == id)
    {
        return Ok(node);
    }
    let mut matches = devices.iter().filter(|node| node.name == name);
    match (matches.next(), matches.next()) {
        (None, _) => Err("node_unknown"),
        (Some(_), Some(_)) => Err("node_ambiguous"),
        (Some(node), None) => Ok(node),
    }
}
