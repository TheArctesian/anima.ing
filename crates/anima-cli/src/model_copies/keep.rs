//! `anima model pin` and `anima model unpin <device> <name:tag>`: whether a machine keeps a copy
//! loaded, and how long after its last use it unloads it (K11 Section 11.1, FIT-022, FIT-023).

use super::copies::fetch;
use super::documents::{ModelCopyKeep, model_copy_keep};
use super::policy::{self, Observation};
use crate::devices::get::resolve;
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;
use serde::Serialize;

const DEFAULT_IDLE_SECONDS: u32 = 900;

#[derive(Debug, clap::Args)]
pub struct KeepArgs {
    /// The device's ID or its exact name.
    device: String,
    /// The variant of the copy, name:tag.
    model: String,
    /// The exact copy ID from model copies, required if the machine has multiple copies at this address.
    #[arg(long)]
    copy_id: Option<String>,
    /// Seconds with no use before the machine unloads the copy, 60 to 86400 (default 900).
    #[arg(long)]
    idle_seconds: Option<u32>,
    /// Read the queued job and the last reported load after submitting the request.
    #[arg(long)]
    status: bool,
}

/// What a machine keeps for one copy.
pub struct Keep<'a> {
    pub device: &'a str,
    pub model: &'a str,
    pub copy_id: Option<&'a str>,
    pub pinned: bool,
    pub idle_seconds: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct KeepReceipt {
    pub job: String,
    pub copy_id: String,
    pub device_id: String,
    pub requested_pinned: bool,
    pub requested_idle_seconds: u32,
    pub observation: Observation,
}

pub(crate) async fn request(
    hub: &Hub,
    keep: &Keep<'_>,
    status: bool,
) -> Result<KeepReceipt, Failure> {
    let device_id = resolve(hub, keep.device).await?;
    let mut matches = fetch(hub).await?.into_iter().filter(|copy| {
        copy.place.id == device_id
            && copy.address == keep.model
            && keep.copy_id.is_none_or(|id| copy.id == id)
    });
    let copy = matches.next().ok_or_else(|| Failure::NotFound {
        message: format!("{} has no copy of {}.", keep.device, keep.model),
        hint: Some(Hint::run("anima model copies".to_owned())),
    })?;
    if matches.next().is_some() {
        return Err(Failure::Conflict {
            message: "This machine has multiple matching copies. Read model copies and select the exact copy ID.".to_owned(),
        });
    }
    let copy_id = copy.id;
    let job = hub
        .run::<ModelCopyKeep>(model_copy_keep::Variables {
            id: copy_id.clone(),
            keep: model_copy_keep::ModelKeepInput {
                pinned: keep.pinned,
                idle_seconds: keep.idle_seconds.map(i64::from),
            },
        })
        .await?
        .keep_model_copy;
    let observation = if status {
        policy::observe(hub, &copy_id, &device_id, &job).await
    } else {
        Observation::default()
    };
    Ok(KeepReceipt {
        job,
        copy_id,
        device_id,
        requested_pinned: keep.pinned,
        requested_idle_seconds: keep.idle_seconds.unwrap_or(DEFAULT_IDLE_SECONDS),
        observation,
    })
}

impl KeepArgs {
    /// Prints the job that carries the keep to the machine.
    ///
    /// # Errors
    /// The hub’s refusal or the copy or machine could not be resolved.
    pub async fn run(self, invocation: &Invocation, pinned: bool) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let asked = Keep {
            device: &self.device,
            model: &self.model,
            copy_id: self.copy_id.as_deref(),
            pinned,
            idle_seconds: self.idle_seconds,
        };
        let receipt = request(&hub, &asked, self.status).await?;
        if self.status {
            return invocation.output.data(&receipt, status_table);
        }
        invocation.output.data(&receipt.job, |job| {
            let mut table = Table::record();
            table.pair("Address", self.model.as_str());
            table.pair("Pinned", if pinned { "yes" } else { "no" });
            table.pair("Job", job.as_str());
            table
        })
    }
}

fn status_table(receipt: &KeepReceipt) -> Table {
    let mut table = Table::record();
    table.pair("Copy ID", receipt.copy_id.as_str());
    table.pair("Machine ID", receipt.device_id.as_str());
    table.pair(
        "Requested pin",
        if receipt.requested_pinned {
            "yes"
        } else {
            "no"
        },
    );
    table.pair(
        "Requested idle",
        format!("{} s", receipt.requested_idle_seconds),
    );
    table.pair("Job", receipt.job.as_str());
    let observed = &receipt.observation;
    if let Some(status) = &observed.job_status {
        table.pair("Job state", enum_name(&status.state));
        if let Some(reason) = &status.reason {
            table.pair("Job reason", reason.as_str());
        }
    } else {
        table.pair(
            "Job state",
            observed.job_read_error.as_deref().unwrap_or("Unknown"),
        );
    }
    if let Some(memory) = &observed.memory {
        table.pair("Observed load", policy::load_text(memory));
        if let Some(load) = &memory.observed_load {
            table.pair("Load report accepted at", load.read_at.as_str());
        }
    } else {
        table.pair(
            "Observed load",
            observed.load_read_error.as_deref().unwrap_or("Unknown"),
        );
    }
    table.pair("Persisted policy", "Unknown");
    table
}
