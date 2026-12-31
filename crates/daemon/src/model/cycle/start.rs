//! `server_start` (Section 6): the launch of a `llama_server` in router mode with an empty preset.

use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::command;
use daemon_core::model_work::names::{Backend, Runtime, Word as _};
use daemon_core::model_work::releases::{self, Release};
use daemon_core::model_work::settings::ServerSettings;
use uuid::Uuid;

use super::{Node, PRESET, TEMPORARY};
use crate::model::install;
use crate::model::server::{self, Launch};
use crate::model::supervise::{Server, ServerState, Servers};

fn api_key() -> Option<zeroize::Zeroizing<String>> {
    let mut bytes = zeroize::Zeroizing::new([0u8; 32]);
    getrandom::fill(bytes.as_mut()).ok()?;
    Some(zeroize::Zeroizing::new(STANDARD.encode(bytes.as_ref())))
}

impl Node {
    /// The server `id` of an installed `release`, with the `arguments` of a port.
    pub(super) fn server_for(
        &self,
        id: Uuid,
        release: &Release,
        arguments: impl Fn(u16) -> Vec<String> + Send + 'static,
    ) -> Result<Server, Cause> {
        if self.settings.sandbox {
            // TODO(L1-6 follow-up): the sandbox profiles are not built, so with the setting on no server starts (Section 9).
            return Err(Cause::IsolationFailed);
        }
        releases::accepted(release)?;
        let entry = self
            .sources
            .find(release, self.os.as_str(), self.architecture.as_str())?;
        let variable = match release.runtime {
            Runtime::LlamaServer => command::LLAMA_KEY_VARIABLE,
            Runtime::AnimaSpeech => command::SPEECH_KEY_VARIABLE,
            Runtime::MlxLm | Runtime::Vllm => return Err(Cause::RuntimeNotInstalled),
        };
        if !install::installed(&self.folders, release, entry) {
            return Err(Cause::RuntimeNotInstalled);
        }
        let program = self.folders.release(release).join(&entry.program);
        let bin = program.parent().unwrap_or(Path::new("/")).to_path_buf();
        let place = self.folders.server(id);
        let state = self.folders.state.clone();
        let launcher = self.launcher.clone();
        let ports = self.ports.clone();
        let cuda = release.backend == Backend::Cuda;
        let launch = move || {
            let port = server::free_port(ports.clone())?;
            let key = api_key()?;
            let temporary = place.join(TEMPORARY);
            let mut environment = command::environment(&temporary, &bin, (variable, &key));
            if cuda {
                environment.push(("CUDA_DEVICE_ORDER".into(), "PCI_BUS_ID".into()));
            }
            Some((
                Launch {
                    program: program.clone(),
                    arguments: arguments(port),
                    environment,
                    state: state.clone(),
                    temporary,
                    ring: place.join("output.log"),
                    key,
                    place: place.clone(),
                    server: id,
                    launcher: launcher.clone(),
                },
                port,
            ))
        };
        Ok(Server {
            release: release.clone(),
            bundle: entry.bundle,
            runtime: release.runtime.as_str(),
            launch: Box::new(launch),
            running: None,
            record: daemon_core::model_work::supervision::Supervision::default(),
            state: ServerState::Starting,
            since: 0,
            restart_at: None,
            watch: daemon_core::model_work::loopback::Watch::default(),
        })
    }

    /// `server_start`: the server starts again with an empty preset, so it holds no copy (Section 11.1).
    pub(super) async fn start(
        &self,
        server: Uuid,
        release: &Release,
        settings: &ServerSettings,
    ) -> Result<(), Cause> {
        crate::model::folders::make_all(&self.folders).map_err(|_| Cause::LimitDisk)?;
        if release.runtime != Runtime::LlamaServer {
            return Err(Cause::RuntimeNotInstalled);
        }
        let (words, preset) = (settings.clone(), self.folders.server(server).join(PRESET));
        let started = self.server_for(server, release, move |port| {
            command::llama_arguments(&words, port, &preset)
        })?;
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        let vulkan = release.backend == Backend::Vulkan && started.bundle.is_some();
        install::check(release.backend, started.bundle).await?;
        let clock = self.started;
        self.servers.lock().await.stop(server).await;
        self.loads
            .for_order()
            .await
            .server_started(server, crate::model::load::now());
        let place = self.folders.server(server);
        crate::model::folders::write_private(&place, "", PRESET, b"version = 1\n")
            .map_err(|_| Cause::LimitDisk)?;
        let ready = Servers::ready(started, move || clock.elapsed().as_secs()).await?;
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        if vulkan {
            self.loads.for_order().await.vulkan_router(server);
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        if release.backend == Backend::Cuda && crate::model::magnitude::compatible(settings) {
            let mut loads = self.loads.for_order().await;
            loads.cuda_router(server, self.launcher.clone());
            loads.pool_release(server, &release.version);
        }
        self.servers.lock().await.ready_server(server, ready);
        Ok(())
    }
}
