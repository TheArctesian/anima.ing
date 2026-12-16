//! The device ID names its managed router. Explicit server orders keep their own IDs.
use super::{Cause, Node, Order, Parameters, install};
use crate::model::supervise::ServerState;
use daemon_core::model_work::{
    names::{Actor, Backend, Runtime, Word},
    releases::{self, Release},
    settings::ServerSettings,
};

impl Node {
    fn candidates(&self, cuda: bool) -> Vec<Release> {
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
                || (entry.bundle.is_some() && release.backend == Backend::Cuda && !cuda)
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
        if !self.switch_on {
            return Err(Cause::SwitchOff);
        }
        if self.settings.sandbox {
            return Err(Cause::IsolationFailed);
        }
        let (existing, mut tried) = self.current_router(server).await?;
        if let Some(last) = existing {
            let result = self.run_load(order).await;
            if !self.can_retry(result).await {
                return result;
            }
            tried.push(last);
            self.stop_server(*server).await?;
        }
        self.try_backends(order, *copy, tried).await
    }

    async fn current_router(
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
        copy: uuid::Uuid,
        mut tried: Vec<Release>,
    ) -> Result<(), Cause> {
        let mut failed = Cause::RuntimeNotInstalled;
        let cuda = self.sources.sources.iter().any(|s| {
            s.os == self.os.as_str()
                && s.architecture == self.architecture.as_str()
                && s.bundle.is_some()
                && s.backend == Backend::Cuda.as_str()
        }) && compatible_driver().await;
        let mut choices = self.candidates(cuda);
        if !choices.is_empty() {
            self.sample_if_idle().await;
        }
        self.servers.lock().await.history.rank(copy, &mut choices);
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
        self.servers.lock().await.automatic = Some(self.device);
        let result = self.run_load(order).await;
        tracing::info!(backend=?release.backend, elapsed_ms=start.elapsed().as_millis(),success=result.is_ok(),"Managed router load");
        result
    }
}

// CUDA 12.x minor compatibility on Linux x86_64 starts with 525.60.13.
// Probe the driver before fetching the default archive and CUDA libraries.
// Locally configured releases can target different drivers.
async fn compatible_driver() -> bool {
    use std::time::Duration;
    let mut command = tokio::process::Command::new("/usr/bin/nvidia-smi");
    command.env_clear().kill_on_drop(true).args([
        "--query-gpu=driver_version",
        "--format=csv,noheader,nounits",
    ]);
    let Ok(Ok(out)) = tokio::time::timeout(Duration::from_secs(4), command.output()).await else {
        return false;
    };
    out.status.success() && std::str::from_utf8(&out.stdout).is_ok_and(supports_cuda)
}

fn supports_cuda(versions: &str) -> bool {
    !versions.is_empty()
        && versions.lines().all(|line| {
            let mut parts = line.trim().split('.');
            let mut component = || parts.next()?.parse::<u32>().ok();
            let (Some(major), Some(minor)) = (component(), component()) else {
                return false;
            };
            let patch = match parts.next() {
                Some(n) => n.parse::<u32>().ok(),
                None => Some(0),
            };
            parts.next().is_none() && patch.is_some_and(|n| (major, minor, n) >= (525, 60, 13))
        })
}

#[cfg(test)]
mod tests {
    use super::supports_cuda;

    #[test]
    fn check_cuda_compatibility_before_the_first_download() {
        assert!(supports_cuda("525.60.13\n"));
        assert!(supports_cuda("595.45\n595.45\n"));
        assert!(!supports_cuda("525.60.12"));
        assert!(!supports_cuda("535.10.1\nN/A\n"));
        assert!(!supports_cuda(""));
    }
}
