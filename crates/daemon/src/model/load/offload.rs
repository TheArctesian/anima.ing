//! Admission before the ordinary llama.cpp reservation. Selection is per load,
//! never per request. A rejected candidate leaves the original load untouched.
use super::{Ask, At, Loads, OnNode};
use crate::model::{
    magnitude::{self, Resident},
    pull,
};
use daemon_core::model_work::memory::{Held, room::SETTLE_SECONDS};
use daemon_core::model_work::{cause::Cause, memory::OnServer};
use std::time::{Duration, Instant};
use tempfile::TempDir;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Attempt {
    Ready,
    Excluded,
    Unknown,
}

impl Attempt {
    pub fn ready(self) -> bool {
        self == Self::Ready
    }

    // The local engine is still a candidate on a transport failure, a
    // transient setup error, missing hardware readings or a failed timing.
    fn failed(error: &magnitude::Error) -> Self {
        match error {
            magnitude::Error::Unsupported | magnitude::Error::Probe | magnitude::Error::Budget => {
                Self::Excluded
            }
            _ => Self::Unknown,
        }
    }
}

impl Loads {
    pub(in crate::model) fn pool_release(&mut self, server: Uuid, version: &str) {
        self.pool.releases.remove(&server);
        if version == daemon_core::model_work::memory::pool::RELEASE {
            self.pool.releases.insert(server);
        }
    }
    pub(in crate::model) fn cuda_router(&mut self, server: Uuid, launcher: std::path::PathBuf) {
        self.cuda.insert(server, launcher);
    }

    // A spill owns the worker exclusively. Never evict a pin or interrupt an
    // active response to make this optimization possible.
    pub(super) fn release_worker(
        &mut self,
        at: &At<'_>,
        free: &mut Vec<Uuid>,
    ) -> Result<(), Cause> {
        if let Some(worker) = &self.resident {
            let held = &self.copies.get(&worker.copy).ok_or(Cause::MemoryBusy)?.held;
            if !can_switch(held, at.now) {
                return Err(Cause::MemoryBusy);
            }
            if !free.contains(&worker.copy) {
                free.push(worker.copy);
            }
        }
        Ok(())
    }

    pub(super) fn offload_candidate(&self, at: &At<'_>, ask: &Ask<'_>, node: &OnNode) -> bool {
        ask.reserve_bytes.is_none()
            && !node.held.keep.pinned
            && self.cuda.contains_key(&ask.server)
            && self.publication.is_some()
            && magnitude::spills(at, node, pull::bytes_of(&self.folders.models, ask.copy))
    }

    pub(super) async fn try_offload(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        node: &OnNode,
    ) -> Result<Attempt, Cause> {
        if !self.offload_candidate(at, ask, node) {
            return Ok(Attempt::Unknown);
        }
        if self.copies.values().any(|n| !can_switch(&n.held, at.now)) {
            return Err(Cause::MemoryBusy);
        }
        let Some(launcher) = self.cuda.get(&ask.server) else {
            return Ok(Attempt::Unknown);
        };
        let started = Instant::now();
        // Downloads and integrity checks can fail or take minutes. Keep current
        // workers available and recheck their activity before freeing memory.
        let stage = Resident::prepare(&self.folders, node, launcher);
        let Ok(root) = tokio::time::timeout(Duration::from_mins(20), stage)
            .await
            .unwrap_or(Err(magnitude::Error::Deadline))
            .inspect_err(
                |cause| tracing::warn!(%cause,"Worker preparation failed, retaining loaded copies"),
            )
        else {
            return Ok(Attempt::Unknown);
        };
        self.check_idle(at).await?;
        for copy in self.copies.keys().copied().collect::<Vec<_>>() {
            if !self.unload_one(at, copy, false).await {
                return Err(Cause::MemoryBusy);
            }
        }
        self.start_worker(at, node, (started, root)).await
    }

    async fn check_idle(&self, at: &At<'_>) -> Result<(), Cause> {
        for node in self.copies.values() {
            let copy = node.held.copy;
            let used = if let Some(native) = self.resident.as_ref().filter(|w| w.copy == copy) {
                native.usage()
            } else {
                let router = at.routers.get(&node.server).ok_or(Cause::MemoryBusy)?;
                router.usage(copy).await.ok_or(Cause::MemoryBusy)?
            };
            if used.in_progress != 0
                || used.decodes != node.decodes
                || !can_switch(&node.held, at.now)
            {
                return Err(Cause::MemoryBusy);
            }
        }
        Ok(())
    }

    async fn start_worker(
        &mut self,
        at: &At<'_>,
        node: &OnNode,
        (started, root): (Instant, TempDir),
    ) -> Result<Attempt, Cause> {
        let copy = node.held.copy;
        let (Some(publication), Some(launcher)) = (&self.publication, self.cuda.get(&node.server))
        else {
            return Ok(Attempt::Unknown);
        };
        let mut candidate = node.clone();
        let worker = match self
            .launch_worker(at, &mut candidate, (launcher, root, started.elapsed()))
            .await
        {
            Ok(Some(worker)) => worker,
            Ok(None) => return Ok(Attempt::Unknown),
            Err(error) => return Ok(Attempt::failed(&error)),
        };
        if !self.pool.sample_worker(&worker, started.elapsed()).await {
            return Ok(Attempt::Unknown);
        }
        let router = at.routers.get(&node.server).ok_or(Cause::CopyUnknown)?;
        let entry = worker.address(node.server).ok_or(Cause::Listener)?;
        if !publication.worker((node.server, &router.key), copy, entry) {
            return Err(Cause::Listener);
        }
        candidate.held.state = OnServer::Ready;
        candidate.held.used_at = super::now();
        tracing::info!(copy=%copy,engine="magnitude", reason="sparse weights exceed memory",startup_ms=started.elapsed().as_millis(),parts=?candidate.held.parts,"Local model ready");
        self.resident = Some(worker);
        self.copies.insert(copy, candidate);
        Ok(Attempt::Ready)
    }
    async fn launch_worker(
        &self,
        at: &At<'_>,
        candidate: &mut OnNode,
        (launcher, root, elapsed): (&std::path::Path, TempDir, Duration),
    ) -> Result<Option<Resident>, magnitude::Error> {
        let start = Resident::start(&self.folders, at, candidate, (launcher, root));
        tokio::time::timeout(Duration::from_mins(20).saturating_sub(elapsed),start).await
            .unwrap_or(Err(magnitude::Error::Deadline))
            .inspect_err(|error|tracing::warn!(reason=%error,"Magnitude unavailable, checking llama.cpp admission"))
    }
}

fn can_switch(held: &Held, now: u64) -> bool {
    !held.keep.pinned
        && held.state == OnServer::Ready
        && (held.returned_unused || now.saturating_sub(held.used_at) >= SETTLE_SECONDS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use daemon_core::model_work::memory::keep::Keep;
    #[test]
    fn v1_replay_worker_rejection_requires_capability_budget_or_validation_evidence() {
        use magnitude::Error;
        for e in [Error::Unsupported, Error::Probe, Error::Budget] {
            assert_eq!(Attempt::failed(&e), Attempt::Excluded);
        }
        for e in [
            Error::Deadline,
            Error::Listener,
            Error::Transport,
            Error::Pending,
            Error::Protocol,
            Error::Status(400),
            Error::Load,
            Error::Inventory,
            Error::Release,
        ] {
            assert_eq!(Attempt::failed(&e), Attempt::Unknown);
        }
    }

    #[test]
    fn switching_protects_the_stream_settle_time_and_pin() {
        let mut held = Held {
            copy: Uuid::nil(),
            state: OnServer::Ready,
            reserved: 1,
            parts: vec![],
            keep: Keep::default(),
            used_at: 2,
            returned_unused: false,
        };
        assert!(!can_switch(&held, 31));
        assert!(can_switch(&held, 32));
        held.state = OnServer::Active;
        assert!(!can_switch(&held, 100));
        held.state = OnServer::Ready;
        held.keep.pinned = true;
        assert!(!can_switch(&held, 100));
    }
}
