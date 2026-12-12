//! Last reported load and independent `model_keep` receipt, using read-only K1 fields (H100).

use serde::Serialize;

use super::documents::{ModelKeepJob, ModelMemoryPolicy, model_keep_job, model_memory_policy};
use crate::failure::Failure;
use crate::hub::Hub;
use crate::output::text::enum_name;

type KeepJob = model_keep_job::ModelKeepJobJobJob;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Memory {
    pub copy_id: String,
    pub device_id: String,
    pub address: String,
    pub observed_load: Option<model_memory_policy::ModelMemoryPolicyModelCopiesLoad>,
    pub persisted_policy: Option<()>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Observation {
    pub memory: Option<Memory>,
    pub job_status: Option<KeepJob>,
    pub load_read_error: Option<String>,
    pub job_read_error: Option<String>,
}

pub(crate) async fn memories(hub: &Hub) -> Result<Vec<Memory>, Failure> {
    use model_memory_policy::HostPlaceKind::MACHINE;
    Ok(hub
        .run::<ModelMemoryPolicy>(model_memory_policy::Variables)
        .await?
        .model_copies
        .into_iter()
        .filter(|copy| matches!(copy.place.kind, MACHINE))
        .map(|copy| Memory {
            copy_id: copy.id,
            device_id: copy.place.id,
            address: copy.address,
            observed_load: copy.load,
            persisted_policy: None,
        })
        .collect())
}

pub(crate) async fn job(hub: &Hub, id: &str, device: &str) -> Result<Option<KeepJob>, Failure> {
    Ok(hub
        .run::<ModelKeepJob>(model_keep_job::Variables { id: id.to_owned() })
        .await?
        .job
        .map(|detail| detail.job)
        .filter(|job| {
            job.id == id
                && job.kind == "model"
                && job.type_ == "model_keep"
                && (job.device_id.as_deref() == Some(device)
                    || (job.device_id.is_none()
                        && matches!(job.state, model_keep_job::WorkJobState::QUEUED)))
        }))
}

pub(crate) async fn observe(hub: &Hub, copy: &str, device: &str, id: &str) -> Observation {
    let (memories, job) = tokio::join!(memories(hub), job(hub, id, device));
    let (memory, load_read_error) = match memories {
        Ok(copies) => (
            copies
                .into_iter()
                .find(|row| row.copy_id == copy && row.device_id == device),
            None,
        ),
        Err(error) => (None, Some(error.code().to_owned())),
    };
    let (job_status, job_read_error) = match job {
        Ok(job) => (job, None),
        Err(error) => (None, Some(error.code().to_owned())),
    };
    Observation {
        memory,
        job_status,
        load_read_error,
        job_read_error,
    }
}

pub(crate) fn load_text(memory: &Memory) -> String {
    memory.observed_load.as_ref().map_or_else(
        || "Unknown".to_owned(),
        |load| {
            let pinned = if load.pinned { "pinned" } else { "unpinned" };
            format!(
                "{} · {pinned} · {} s",
                enum_name(&load.state),
                load.idle_seconds
            )
        },
    )
}
