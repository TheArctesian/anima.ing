//! Admission before the ordinary llama.cpp reservation. Selection is per load,
//! never per request. A rejected candidate leaves the original load untouched.
use super::{Ask, At, Loads, OnNode};
use crate::model::magnitude::Resident;
use daemon_core::model_work::{cause::Cause, memory::OnServer};
use std::time::Duration;
use uuid::Uuid;

impl Loads {
    pub(in crate::model) fn cuda_router(&mut self, server: Uuid, launcher: std::path::PathBuf) {
        self.cuda.insert(server, launcher);
    }

    pub(super) async fn try_offload(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        node: &OnNode,
    ) -> Result<bool, Cause> {
        if self.resident.is_some() {
            return Err(Cause::MemoryBusy);
        }
        if !self.copies.is_empty() || ask.reserve_bytes.is_some() || node.held.keep.pinned {
            return Ok(false);
        }
        let (Some(publication), Some(launcher)) = (&self.publication, self.cuda.get(&ask.server))
        else {
            return Ok(false);
        };
        let mut candidate = node.clone();
        let start = Resident::start(&self.folders, at, &mut candidate, launcher);
        let worker = match tokio::time::timeout(Duration::from_mins(20), start).await {
            Ok(Ok(Some(worker))) => worker,
            Ok(Ok(None)) => return Ok(false),
            Ok(Err(error)) => {
                tracing::warn!(reason=%error,"Magnitude unavailable, checking llama.cpp admission");
                return Ok(false);
            }
            Err(_) => {
                tracing::warn!("Magnitude startup timed out, checking llama.cpp admission");
                return Ok(false);
            }
        };
        let router = at.routers.get(&ask.server).ok_or(Cause::CopyUnknown)?;
        let entry = worker.address(ask.server).ok_or(Cause::Listener)?;
        if !publication.worker((ask.server, &router.key), ask.copy, entry) {
            return Err(Cause::Listener);
        }
        candidate.held.state = OnServer::Ready;
        candidate.held.used_at = super::now();
        self.resident = Some(worker);
        self.copies.insert(ask.copy, candidate);
        Ok(true)
    }
}
