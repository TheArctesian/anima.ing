//! What the engine says about a container. Its environment is not read: it holds secrets.

use std::{collections::BTreeMap, net::IpAddr};

use serde::Deserialize;

use super::Fault;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Inspected {
    id: String,
    #[serde(default)]
    restart_count: u32,
    config: Labelled,
    state: State,
    network_settings: Networks,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Labelled {
    labels: Option<BTreeMap<String, String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct State {
    status: String,
    exit_code: i64,
    #[serde(rename = "OOMKilled", default)]
    out_of_memory: bool,
    health: Option<HealthState>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct HealthState {
    status: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Networks {
    networks: Option<BTreeMap<String, Network>>,
}

#[derive(Deserialize)]
struct Network {
    #[serde(rename = "IPAddress", default)]
    address: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Container {
    pub id: String,
    pub service: String,
    pub status: String,
    pub exit_code: i64,
    pub out_of_memory: bool,
    pub restarts: u32,
    /// `None` for an image and a file with no health check.
    pub health: Option<String>,
    pub address: Option<IpAddr>,
}

impl Container {
    pub(crate) fn is_ready(&self) -> bool {
        self.status == "running" && self.health.as_deref().is_none_or(|one| one == "healthy")
    }
}

pub(super) fn read(answer: &str) -> Result<Vec<Container>, Fault> {
    let inspected: Vec<Inspected> = serde_json::from_str(answer).map_err(|_| Fault::Unusable)?;
    Ok(inspected
        .into_iter()
        .map(|one| Container {
            id: one.id,
            service: one
                .config
                .labels
                .and_then(|mut labels| labels.remove("com.docker.compose.service"))
                .unwrap_or_default(),
            status: one.state.status,
            exit_code: one.state.exit_code,
            out_of_memory: one.state.out_of_memory,
            restarts: one.restart_count,
            health: one
                .state
                .health
                .map(|health| health.status)
                .filter(|status| status != "none"),
            address: one
                .network_settings
                .networks
                .unwrap_or_default()
                .into_values()
                .find_map(|network| network.address.parse().ok()),
        })
        .collect())
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(crate) struct VolumeSize {
    pub name: String,
    /// A rounded size with its unit, for example `1.25MB`: the engine gives no exact one here.
    pub size: String,
}

pub(super) fn volume_sizes(answer: &str) -> Result<Vec<VolumeSize>, Fault> {
    serde_json::from_str::<Option<Vec<VolumeSize>>>(answer)
        .map(Option::unwrap_or_default)
        .map_err(|_| Fault::Unusable)
}
