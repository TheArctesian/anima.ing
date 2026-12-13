//! The device ID names its managed router. Explicit server orders keep their own IDs.
use super::{Cause, Node, Order, Parameters, install};
use crate::model::supervise::ServerState;
use daemon_core::model_work::{
    names::{Actor, Backend, Runtime, Word},
    releases::{self, Release},
    settings::ServerSettings,
};

impl Node {
    fn candidates(&self) -> Vec<Release> {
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
            {
                continue;
            }
            let installed = install::installed(&self.folders, &release, entry);
            let number = Release::number(release.runtime, &release.version);
            choices.push(((!installed, rank, std::cmp::Reverse(number)), release));
        }
        choices.sort_by_key(|(score, _)| *score);
        choices.into_iter().map(|(_, release)| release).collect()
    }

    pub(super) async fn automatic_load(&self, order: &Order) -> Result<(), Cause> {
        let Parameters::Load {
            server,
            automatic_share: Some(_),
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
        let mut tried = Vec::new();
        let existing = {
            let servers = self.servers.lock().await;
            let backend = servers
                .automatic
                .filter(|(id, _)| id == server)
                .map(|(_, b)| b);
            match servers.map.get(server).map(|s| &s.state) {
                Some(ServerState::Ready) => Some(backend.ok_or(Cause::RuntimeNotConfigured)?),
                Some(ServerState::Starting | ServerState::Restarting) => {
                    return Err(Cause::MemoryBusy);
                }
                Some(ServerState::Failed(Cause::StartFailed)) => {
                    if let Some(b) = backend {
                        tried.push(b);
                    }
                    None
                }
                Some(ServerState::Failed(reason)) => return Err(*reason),
                _ => None,
            }
        };
        if let Some(backend) = existing {
            let result = self.run_load(order).await;
            if !self.can_retry(result).await {
                return result;
            }
            tried.push(backend);
            self.stop_server(*server).await?;
        }
        self.try_backends(order, *copy, tried).await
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
        copy: uuid::Uuid,
        mut tried: Vec<Backend>,
    ) -> Result<(), Cause> {
        let mut failed = Cause::RuntimeNotInstalled;
        let mut choices = self.candidates();
        self.servers.lock().await.history.rank(copy, &mut choices);
        // Give a failed backend one last chance when it is the only installed choice.
        if choices.iter().all(|r| tried.contains(&r.backend)) {
            tried.clear();
        }
        for release in choices {
            if tried.contains(&release.backend) {
                continue;
            }
            tried.push(release.backend);
            if let Err(cause) = install::install(&release, &self.place()).await {
                failed = cause;
                continue;
            }
            let started = std::time::Instant::now();
            let result = self.first_load(order, &release).await;
            self.servers
                .lock()
                .await
                .history
                .record((copy, &release), result, started.elapsed());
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
        self.servers.lock().await.automatic = Some((self.device, release.backend));
        let result = self.run_load(order).await;
        tracing::info!(backend=?release.backend, elapsed_ms=start.elapsed().as_millis(),success=result.is_ok(),"Managed router load");
        result
    }
}
