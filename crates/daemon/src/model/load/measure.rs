//! `model_measure` (K11 Sections 2, 4 and 11; PULL-011): the fixed request of the daemon to a copy that is loaded
//! on a server, through the probe process. A correct answer makes the copy `validated` on this node.

use std::path::Path;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::memory::OnServer;
use daemon_core::model_work::names::{Probe, Word as _};
use daemon_core::model_work::router::probe::{ProbeOrder, request};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Shared, routers};
use crate::model::supervise;

/// What a `model_measure` asks.
#[derive(Clone, Copy)]
pub struct Measure {
    pub server: Uuid,
    pub copy: Uuid,
    pub probe: Probe,
}

impl Shared {
    /// Holds the loads while the probe runs, so that no unload takes the copy away from it.
    ///
    /// # Errors
    /// `member_unknown` for a probe that this version does not send, `copy_not_ready` when the copy is not ready on
    /// the server, `listener` when the listener of its port is not the server's own, and `probe_failed`.
    pub async fn measure(
        &self,
        servers: &supervise::Shared,
        program: &Path,
        ask: Measure,
    ) -> Result<Value, Cause> {
        request(ask.probe, ask.copy).ok_or(Cause::MemberUnknown)?;
        let guard = self.for_order().await;
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        let mut loads = guard;
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        let loads = guard;
        let ready = loads.copies.get(&ask.copy).is_some_and(|on| {
            on.server == ask.server && matches!(on.held.state, OnServer::Ready | OnServer::Active)
        });
        if !ready {
            return Err(Cause::CopyNotReady);
        }
        let router = routers(servers)
            .await
            .remove(&ask.server)
            .ok_or(Cause::CopyNotReady)?;
        let owned = servers.lock().await.owned_port(ask.server).await;
        if owned != Some(router.port) {
            return Err(Cause::Listener);
        }
        let order = ProbeOrder {
            port: router.port,
            key: router.key.as_str().to_owned(),
            copy: ask.copy,
            probe: ask.probe.as_str().to_owned(),
            parent: std::process::id(),
        };
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        let (order, id) =
            if let Some(worker) = loads.resident.as_mut().filter(|w| w.copy == ask.copy) {
                if !worker.healthy(&router.key).await {
                    return Err(Cause::Listener);
                }
                (
                    ProbeOrder {
                        port: worker.port,
                        key: worker.running.key.to_string(),
                        ..order
                    },
                    Some(worker.model.clone()),
                )
            } else {
                (order, None)
            };
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        let id = None;
        let result = super::probe::measure_target(program, &order, id).await;
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        if result.is_err() {
            loads.withdraw(ask.copy);
        }
        result?;
        let models = &loads.folders.models;
        let files = std::fs::read_dir(models.join("copies").join(ask.copy.to_string()))
            .map_or(0, |entries| entries.filter_map(Result::ok).count());
        let bytes = crate::model::pull::bytes_of(models, ask.copy);
        drop(loads);
        // The members of a copy in a result (Section 3), as a pull gives them.
        Ok(json!({ "copy": ask.copy, "copyState": "validated", "bytes": bytes, "files": files }))
    }
}
