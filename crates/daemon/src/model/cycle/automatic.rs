//! The device ID names its managed router. Explicit server orders keep their own IDs.
use super::{Cause, Node, Order, Parameters, install};
use crate::model::supervise::ServerState;
use daemon_core::model_work::{
    names::{Actor, Backend, Runtime, Word},
    releases::{self, Release},
    settings::ServerSettings,
};

impl Node {
    pub(super) fn candidates(&self) -> Vec<Release> {
        let backends = [
            Backend::Cuda,
            Backend::Metal,
            Backend::Rocm,
            Backend::Vulkan,
            Backend::Cpu,
        ];
        let mut choices = Vec::new();
        for entry in &self.sources.sources {
            let Some(rank) = backends.iter().position(|b| b.as_str() == entry.backend) else {
                continue;
            };
            let release = Release {
                runtime: Runtime::LlamaServer,
                backend: backends[rank],
                version: entry.version.clone(),
            };
            if entry.runtime != release.runtime.as_str()
                || entry.os != self.os.as_str()
                || entry.architecture != self.architecture.as_str()
                || releases::accepted(&release).is_err()
                // The signed candidate requires explicit qualification on real AMD hardware.
                || (entry.bundle.is_some() && release.backend == Backend::Vulkan)
            {
                continue;
            }
            let installed = install::installed(&self.folders, &release, entry);
            let number = Release::number(release.runtime, &release.version);
            choices.push(((rank, !installed, std::cmp::Reverse(number)), release));
        }
        choices.sort_by_key(|(score, _)| *score);
        choices.into_iter().map(|(_, release)| release).collect()
    }

    pub(super) async fn automatic_load(&self, order: &Order) -> Result<(), Cause> {
        let Parameters::Load {
            server,
            automatic_share: Some(share),
            copy,
            settings,
            keep,
            reserve_bytes,
            ..
        } = &order.parameters
        else {
            return Err(Cause::MemberUnknown);
        };
        if *server != self.device
            || order.actor != Actor::Hub
            || keep.is_some()
            || reserve_bytes.is_some()
            || settings
                != &(ServerSettings {
                    context_tokens: Some(4096),
                    ..Default::default()
                })
        {
            return Err(Cause::MemberUnknown);
        }
        if !self.switch_on {
            return Err(Cause::SwitchOff);
        }
        if self.settings.sandbox {
            return Err(Cause::IsolationFailed);
        }
        let workload = (*copy, *share);
        let (existing, mut tried) = self.current_router(server).await?;
        if let Some(last) = existing {
            if self.better_installed(workload, &last).await
                && self.loads.for_order().await.can_sample()
            {
                self.stop_server(*server).await?;
                return self.try_backends(order, workload, tried).await;
            }
            let result = self.run_load(order).await;
            if !self.can_retry(result).await {
                return result;
            }
            tried.push(last);
            self.stop_server(*server).await?;
        }
        self.try_backends(order, workload, tried).await
    }

    async fn better_installed(&self, workload: (uuid::Uuid, u8), current: &Release) -> bool {
        let mut choices = self.candidates();
        let servers = self.servers.lock().await;
        servers.history.rank(workload, &mut choices);
        choices.first().is_some_and(|next| {
            next != current
                && servers.history.replace(workload, current, next)
                && self
                    .sources
                    .find(next, self.os.as_str(), self.architecture.as_str())
                    .is_ok_and(|entry| install::installed(&self.folders, next, entry))
        })
    }

    pub(super) async fn current_router(
        &self,
        server: &uuid::Uuid,
    ) -> Result<(Option<Release>, Vec<Release>), Cause> {
        let mut tried = Vec::new();
        let existing = {
            let servers = self.servers.lock().await;
            let release = servers
                .map
                .get(server)
                .filter(|_| servers.automatic == Some(*server))
                .map(|s| s.release.clone());
            match servers.map.get(server).map(|s| &s.state) {
                Some(ServerState::Ready) => Some(release.ok_or(Cause::RuntimeNotConfigured)?),
                Some(ServerState::Starting | ServerState::Restarting) => {
                    return Err(Cause::MemoryBusy);
                }
                Some(ServerState::Failed(Cause::StartFailed)) => {
                    if let Some(last) = release {
                        tried.push(last);
                    }
                    None
                }
                Some(ServerState::Failed(reason)) => return Err(*reason),
                _ => None,
            }
        };
        Ok((existing, tried))
    }

    async fn run_load(&self, order: &Order) -> Result<(), Cause> {
        self.loads
            .run(&order.parameters, &self.servers)
            .await
            .ok_or(Cause::TypeUnknown)?
    }

    async fn can_retry(&self, result: Result<(), Cause>) -> bool {
        matches!(result, Err(Cause::LoadCrash | Cause::StartFailed))
            && !self.loads.for_order().await.holds_any(self.device)
    }

    async fn try_backends(
        &self,
        order: &Order,
        workload: (uuid::Uuid, u8),
        mut tried: Vec<Release>,
    ) -> Result<(), Cause> {
        let mut failed = Cause::RuntimeNotInstalled;
        let mut choices = self.candidates();
        if !choices.is_empty() {
            self.sample_if_idle().await;
        }
        self.servers
            .lock()
            .await
            .history
            .rank(workload, &mut choices);
        // Retry an old failure only when no other release can serve the copy.
        if choices.iter().all(|r| tried.contains(r)) {
            tried.clear();
        }
        for release in choices {
            if tried.contains(&release) {
                continue;
            }
            tried.push(release.clone());
            if let Err(cause) = install::install(&release, &self.place()).await {
                failed = cause;
                continue;
            }
            let started = std::time::Instant::now();
            let result = self.first_load(order, &release).await;
            self.servers.lock().await.history.record(
                (workload, &release),
                result,
                started.elapsed(),
            );
            if !self.can_retry(result).await {
                return result;
            }
            if self.servers.lock().await.map.contains_key(&self.device) {
                self.stop_server(self.device).await?;
            }
            failed = result.err().unwrap_or(Cause::LoadCrash);
        }
        Err(failed)
    }

    async fn first_load(&self, order: &Order, release: &Release) -> Result<(), Cause> {
        let start = std::time::Instant::now();
        self.start(self.device, release, &ServerSettings::default())
            .await?;
        self.servers.lock().await.automatic = Some(self.device);
        let result = self.run_load(order).await;
        tracing::info!(backend=?release.backend, elapsed_ms=start.elapsed().as_millis(),success=result.is_ok(),"Managed router load");
        result
    }
}
