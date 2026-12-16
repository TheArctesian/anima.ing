//! Routing from the hub's validated local-copy and model-report records.

use super::{Bound, demand};
use async_graphql::{ID, SimpleObject};
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;

use super::catalog::{Error, ModelAddressNode, load_name};
use crate::{
    fleet::events::ClientAddr,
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
    ids::{CopyId, DeviceId},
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
    pub(super) step: Option<&'static str>,
    pub(super) load_job: Option<ID>,
    copy: Option<ID>,
    node: Option<ModelAddressNode>,
    server: Option<ID>,
    load: Option<&'static str>,
    engine: Option<&'static str>,
    choice: Option<&'static str>,
    code: Option<&'static str>,
    retry_after: Option<i32>,
    resolved: Option<ModelAddressResolved>,
}

impl ModelAddressRoute {
    pub(super) fn pending(code: &'static str, id: CopyId) -> Self {
        if code != "loading" {
            return Self::refused(code);
        }
        Self {
            load: Some("loading"),
            copy: Some(ID(id.to_string())),
            retry_after: Some(2),
            ..Self::default()
        }
    }

    pub(super) fn refused(code: &'static str) -> Self {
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
    (bound, client, callers, waiter): (
        &Bound,
        ClientAddr,
        &super::stop::Waiters,
        Option<uuid::Uuid>,
    ),
    (address, requested, wait, refresh): (&str, Option<&str>, i32, bool),
    now: DateTime<Utc>,
) -> Result<ModelAddressRoute, Error> {
    use ModelAddressRoute as Route;
    if !(0..=900).contains(&wait) {
        return Ok(Route::refused("wait_refused"));
    }
    let device = bound.device;
    let nodes = devices::list(db).await?;
    let local = match local_node(&nodes, device, requested) {
        Ok(node) => node,
        Err(code) => return Ok(Route::refused(code)),
    };
    let loads = loads::by_copy(db).await?;
    let Some(copies) = local_copies(db, device, address, &loads).await? else {
        return Ok(Route::refused("model_unknown"));
    };
    if copies.is_empty() {
        return Ok(Route::refused("no_validated_copy"));
    }
    let statuses = policy::statuses(db, &[device], now).await?;
    let Some(status) = statuses
        .first()
        .filter(|s| !local.maintenance && s.verdict.is_ok())
    else {
        return Ok(Route::refused("policy_stops"));
    };
    let best = preferred(&copies, &loads, device, now);
    if !refresh && let Some((copy, load)) = best {
        let mut ready = Route::found(local, &copy.copy, load, requested.is_some());
        ready.engine = Some(copy.worker.unwrap_or("llama.cpp"));
        return Ok(ready);
    }
    let Some(one) = copies.iter().max_by_key(|c| {
        (
            loads.contains_key(&(device, c.copy.id)),
            c.status.state == CopyState::Validated,
            c.copy.size_bytes,
            &c.copy.tag,
        )
    }) else {
        return Ok(Route::refused("no_validated_copy"));
    };
    let mut pending = demand::Demand {
        callers,
        waiter,
        refresh,
        bound,
        client,
        share: status.policy.memory_share,
        loads: &loads,
    }
    .advance(db, one, now)
    .await?;
    if pending.load.is_some() {
        pending.node = Some(local.into());
    }
    Ok(pending)
}

pub(super) fn is_fresh(now: DateTime<Utc>, read_at: DateTime<Utc>) -> bool {
    now.signed_duration_since(read_at) <= MAX_REPORT_AGE
}

fn preferred<'a>(
    copies: &'a [Listed],
    loads: &'a std::collections::HashMap<(DeviceId, CopyId), Load>,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Option<(&'a Listed, &'a Load)> {
    copies
        .iter()
        .filter_map(|one| {
            let load = loads.get(&(device, one.copy.id))?;
            (one.status.state == CopyState::Validated
                && is_fresh(now, load.read_at)
                && matches!(load.state, LoadState::Ready | LoadState::Active))
            .then_some((one, load))
        })
        .max_by_key(|(copy, load)| load_priority(copy, load))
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

fn local_node<'a>(
    nodes: &'a [Device],
    device: DeviceId,
    requested: Option<&str>,
) -> Result<&'a Device, &'static str> {
    let local = nodes
        .iter()
        .find(|node| node.id == device)
        .ok_or("node_unknown")?;
    if let Some(requested) = requested
        && find_node(nodes, requested)?.id != device
    {
        return Err("node_remote");
    }
    Ok(local)
}

async fn local_copies(
    db: &PgPool,
    device: DeviceId,
    address: &str,
    loads: &std::collections::HashMap<(DeviceId, CopyId), Load>,
) -> Result<Option<Vec<Listed>>, Error> {
    let models = library::list(db).await?;
    let Some((model, tag)) = resolve(&models, address) else {
        return Ok(None);
    };
    Ok(Some(
        copies::for_loads(db, loads)
            .await?
            .into_iter()
            .filter(|one| {
                let copy = &one.copy;
                copy.device == device
                    && copy.model == model.name
                    && model.variants.iter().any(|variant| variant.tag == copy.tag)
                    && tag.is_none_or(|tag| copy.tag == tag)
                    && demand::eligible(one)
            })
            .collect(),
    ))
}
