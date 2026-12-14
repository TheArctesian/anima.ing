//! The model address catalogue from validated copies and device policy.

use std::collections::{HashMap, HashSet};

use async_graphql::{ID, SimpleObject};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    fleet::{
        compute::{
            copies::{
                self, CopyState,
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

#[derive(Debug, thiserror::Error)]
pub(super) enum Error {
    #[error(transparent)]
    Library(#[from] library::Error),
    #[error(transparent)]
    Copies(#[from] copies::Error),
    #[error(transparent)]
    Devices(#[from] devices::Error),
    #[error(transparent)]
    Policy(#[from] policy::Error),
    #[error(transparent)]
    Jobs(#[from] jobs::Error),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Clone, SimpleObject)]
pub struct ModelAddressNode {
    id: ID,
    name: String,
}

impl From<&Device> for ModelAddressNode {
    fn from(device: &Device) -> Self {
        Self {
            id: ID(device.id.to_string()),
            name: device.name.clone(),
        }
    }
}

#[derive(SimpleObject)]
pub struct ModelAddressCopy {
    node: ModelAddressNode,
    runtime: Option<String>,
    copy_state: &'static str,
    load: Option<&'static str>,
}

#[derive(SimpleObject)]
pub struct ModelAddressVariant {
    tag: String,
    quantisation: String,
    size_bytes: u64,
    copies: Vec<ModelAddressCopy>,
}

#[derive(SimpleObject)]
pub struct ModelAddressFacts {
    alias: Option<String>,
    capabilities: Vec<&'static str>,
    context_length: Option<u32>,
    variants: Vec<ModelAddressVariant>,
}

#[derive(SimpleObject)]
pub struct ModelAddressModel {
    id: String,
    created: i64,
    anima: ModelAddressFacts,
}

pub(super) async fn list(db: &PgPool, now: DateTime<Utc>) -> Result<Vec<ModelAddressModel>, Error> {
    let (models, copies, nodes, loads) = tokio::try_join!(
        async { Ok::<_, Error>(library::list(db).await?) },
        async { Ok::<_, Error>(copies::list(db).await?) },
        async { Ok::<_, Error>(devices::list(db).await?) },
        async { Ok::<_, Error>(loads::by_copy(db).await?) }
    )?;
    let runtimes: HashMap<_, _> = sqlx::query_as::<_, (Uuid, Uuid, String)>(
        "SELECT device_id, server_id, runtime FROM compute.server_runtimes",
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|(device, server, runtime)| ((DeviceId::from(device), server), runtime))
    .collect();
    let ids: Vec<_> = nodes.iter().map(|device| device.id).collect();
    let permitted: HashSet<_> = policy::statuses(db, &ids, now)
        .await?
        .into_iter()
        .filter(|status| status.verdict.is_ok())
        .map(|status| status.device)
        .collect();
    let nodes: HashMap<_, _> = nodes
        .iter()
        .filter(|device| !device.maintenance && permitted.contains(&device.id))
        .map(|device| (device.id, ModelAddressNode::from(device)))
        .collect();
    let mut validated = eligible_copies(&copies, &nodes, &loads, &runtimes);

    let mut entries = Vec::new();
    for model in &models {
        let variants: Vec<_> = model
            .variants
            .iter()
            .filter_map(|variant| {
                let copies = validated.remove(&(model.name.as_str(), variant.tag.as_str()))?;
                Some(ModelAddressVariant {
                    tag: variant.tag.clone(),
                    quantisation: variant.quantisation.clone(),
                    size_bytes: variant.size_bytes(),
                    copies,
                })
            })
            .collect();
        if !variants.is_empty() {
            entries.push(entry(model, &model.name, None, variants));
            entries.extend(
                model
                    .aliases
                    .iter()
                    .map(|alias| entry(model, alias, Some(model.name.clone()), Vec::new())),
            );
        }
    }
    entries.sort_unstable_by(|left, right| left.id.cmp(&right.id));
    Ok(entries)
}

fn eligible_copies<'a>(
    copies: &'a [copies::Listed],
    nodes: &HashMap<DeviceId, ModelAddressNode>,
    loads: &HashMap<(DeviceId, crate::ids::CopyId), Load>,
    runtimes: &HashMap<(DeviceId, Uuid), String>,
) -> HashMap<(&'a str, &'a str), Vec<ModelAddressCopy>> {
    let mut validated = HashMap::<_, Vec<_>>::new();
    for listed in copies.iter().filter(|one| super::demand::eligible(one)) {
        let copy = &listed.copy;
        if let Some(node) = nodes.get(&copy.device) {
            let load = loads.get(&(copy.device, copy.id));
            let runtime = load
                .and_then(|load| runtimes.get(&(copy.device, load.server)))
                .cloned();
            validated
                .entry((copy.model.as_str(), copy.tag.as_str()))
                .or_default()
                .push(ModelAddressCopy {
                    node: node.clone(),
                    runtime,
                    copy_state: match listed.status.state {
                        CopyState::Downloaded => "downloaded",
                        CopyState::Validating => "validating",
                        _ => "validated",
                    },
                    load: load.map(load_name),
                });
        }
    }
    validated
}

fn entry(
    model: &Model,
    name: &str,
    alias: Option<String>,
    variants: Vec<ModelAddressVariant>,
) -> ModelAddressModel {
    ModelAddressModel {
        id: name.to_owned(),
        created: model.added_at.timestamp(),
        anima: ModelAddressFacts {
            alias,
            variants,
            capabilities: model
                .facts
                .capabilities
                .iter()
                .map(|one| one.as_str())
                .collect(),
            context_length: model.facts.context_length,
        },
    }
}

pub(super) fn load_name(load: &Load) -> &'static str {
    match load.state {
        LoadState::Loading => "loading",
        LoadState::Ready => "ready",
        LoadState::Active => "active",
        LoadState::Unloading => "unloading",
    }
}
