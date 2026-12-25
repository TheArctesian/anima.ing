//! One private worker on behalf of one live CUDA router generation.
use super::{Error, Result, Setup, api::Api, choice, release, worker};
use crate::model::{
    address, folders, install,
    load::{At, OnNode},
    pull,
    server::{self, Launch, Running},
    supervise,
};
use daemon_core::model_work::{folders::Folders, loopback::Verdict, memory::Memory, router::Use};
use std::{path::Path, time::Duration};
use tempfile::TempDir;
use uuid::Uuid;
use zeroize::Zeroizing;

pub(in crate::model) struct Resident {
    pub copy: Uuid,
    pub port: u16,
    pub model: String,
    pub running: Running,
    pub strata: bool,
    pub(in crate::model) parent: Zeroizing<String>,
    pub(in crate::model) root: TempDir,
}

fn path(p: &Path) -> Result<String> {
    p.to_str().map(str::to_owned).ok_or(Error::Usage)
}

fn launch(root: &Path, setup: &Setup, port: u16, dirs: (&Folders, &Path)) -> Result<Launch> {
    let config = worker::configure(setup, root, port)?;
    let temporary = root.join("tmp");
    let environment = vec![
        ("MAGNITUDE_ICN_AUTH_TOKEN".into(), config.key.to_string()),
        ("CUDA_CACHE_PATH".into(), path(&config.cuda)?),
        ("HOME".into(), path(root)?),
        ("TMPDIR".into(), path(&temporary)?),
        ("PATH".into(), "/usr/bin:/bin".into()),
    ];
    Ok(Launch {
        program: root.join("bin/magnitude-inference"),
        arguments: config.arguments,
        environment,
        state: dirs.0.state.clone(),
        temporary,
        ring: root.join("output.log"),
        key: config.key,
        place: root.to_owned(),
        server: config.id,
        launcher: dirs.1.to_owned(),
    })
}

async fn install_worker(dirs: &Folders, launcher: &Path) -> Result<TempDir> {
    folders::private_below(&dirs.state, Path::new("magnitude/cuda"))?;
    folders::private_below(&dirs.state, Path::new("servers"))?;
    if folders::free_bytes(&dirs.state)? < install::DEFAULT_RESERVE + (2 << 30) {
        return Err(Error::Usage);
    }
    let archive = release::archive(&dirs.state.join("magnitude"), launcher).await?;
    let servers = dirs.state.join("servers");
    tokio::task::spawn_blocking(move || {
        let root = tempfile::Builder::new()
            .prefix("magnitude-")
            .tempdir_in(servers)?;
        worker::install(&archive, root.path())?;
        Ok(root)
    })
    .await
    .map_err(|_| Error::Release)?
}

async fn listening(running: &mut Running, port: u16) -> Result<()> {
    loop {
        match supervise::verdict_of(running, port).await {
            (Verdict::Loopback, true) => return Ok(()),
            (Verdict::Loopback, false) if running.child.try_wait()?.is_none() => {
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            _ => return Err(Error::Listener),
        }
    }
}

impl Resident {
    fn folder(node: &OnNode) -> Result<std::path::PathBuf> {
        let folder = node.model.parent().ok_or(Error::Inventory)?.to_owned();
        // ICN scans its entire root. Never pass subdirectories, links or side files to it.
        if std::fs::read_dir(&folder)?.any(|entry| {
            !entry.is_ok_and(|e| {
                e.file_type().is_ok_and(|t| t.is_file())
                    && e.path().extension().is_some_and(|x| x == "gguf")
            })
        }) {
            return Err(Error::Inventory);
        }
        Ok(folder)
    }

    pub async fn prepare(dirs: &Folders, node: &OnNode, launcher: &Path) -> Result<TempDir> {
        Self::folder(node)?;
        install_worker(dirs, launcher).await
    }

    pub async fn start(
        dirs: &Folders,
        at: &At<'_>,
        node: &mut OnNode,
        (launcher, root): (&Path, TempDir),
    ) -> Result<Option<Self>> {
        let parent = at
            .routers
            .get(&node.server)
            .ok_or(Error::Listener)?
            .key
            .clone();
        let bytes = pull::bytes_of(&dirs.models, node.held.copy);
        let Some(allocation) = choice::choose(at, node, bytes).await else {
            return Ok(None);
        };
        let folder = Self::folder(node)?;
        let mut setup = Setup {
            folder,
            archive: std::path::PathBuf::new(),
            cache: dirs.state.join("magnitude"),
            budget: allocation.budget,
            prompt: None,
        };
        setup.prepare()?;
        let port = server::free_port(server::PORTS).ok_or(Error::Listener)?;
        let launch = launch(root.path(), &setup, port, (dirs, launcher))?;
        let mut running = server::spawn(&launch).await.map_err(|_| Error::Listener)?;
        tokio::time::timeout(Duration::from_secs(45), listening(&mut running, port))
            .await
            .map_err(|_| Error::Deadline)??;
        let api = Api::new(port, running.key.clone(), running.leader.clone())?;
        let model = api.load(&setup).await?;
        if supervise::verdict_of(&mut running, port).await != (Verdict::Loopback, true) {
            return Err(Error::Listener);
        }
        node.held.parts = vec![
            (Memory::Main, allocation.ram),
            (Memory::Gpu(0), allocation.gpu),
        ];
        node.held.reserved = allocation.ram + allocation.gpu;
        Ok(Some(Self {
            copy: node.held.copy,
            port,
            model,
            running,
            parent,
            strata: false,
            root,
        }))
    }

    pub fn engine(&self) -> &'static str {
        if self.strata {
            "rustingstrata-1.8.5"
        } else {
            "magnitude-0.3.29"
        }
    }
    pub fn address(&self, id: Uuid) -> Option<address::Server> {
        let (engine, release) = if self.strata {
            ("rustingstrata", "1.8.5")
        } else {
            ("magnitude", "0.3.29")
        };
        let mut entry = address::Server::verified(id, engine, self.port, &self.running)?;
        entry.model_id = Some(self.model.clone());
        release.clone_into(&mut entry.release);
        "cuda".clone_into(&mut entry.backend);
        Some(entry)
    }

    pub async fn healthy(&mut self, key: &str) -> bool {
        self.parent.as_str() == key
            && supervise::verdict_of(&mut self.running, self.port).await
                == (Verdict::Loopback, true)
    }

    pub fn usage(&self) -> Use {
        // The address opens one connection per request. Count both ends so that TIME_WAIT
        // also records short requests that completed between two checks.
        let port = format!(":{:04X}", self.port);
        let mut used = Use {
            in_progress: 0,
            decodes: 0,
        };
        let Ok(table) = std::fs::read_to_string("/proc/net/tcp") else {
            return Use {
                in_progress: 1,
                decodes: 0,
            };
        };
        for line in table.lines().skip(1) {
            let mut fields = line.split_whitespace().skip(1);
            let (Some(local), Some(peer), Some(state)) =
                (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if local.ends_with(&port) || peer.ends_with(&port) {
                if state == "01" {
                    used.in_progress += 1;
                }
                if state == "06" {
                    used.decodes += 1;
                }
            }
        }
        used
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daemon_core::model_work::{
        memory::{Held, OnServer, keep::Keep},
        settings::ServerSettings,
    };

    #[tokio::test]
    async fn reject_mixed_folder_before_downloading_or_replacing_a_server() {
        let scratch = tempfile::tempdir().unwrap();
        let folder = scratch.path();
        let folders = Folders {
            state: folder.join("state"),
            models: folder.to_owned(),
            runtimes: folder.join("bin"),
        };
        let node = OnNode {
            fit: None,
            draft_head: false,
            voice: false,
            server: Uuid::nil(),
            model: folder.join("copy.gguf"),
            projector: None,
            settings: ServerSettings::default(),
            decodes: 0,
            held: Held {
                copy: Uuid::nil(),
                state: OnServer::Loading,
                reserved: 1,
                parts: vec![(Memory::Main, 1)],
                keep: Keep::default(),
                used_at: 0,
                returned_unused: false,
            },
        };
        std::fs::write(&node.model, []).unwrap();
        assert_eq!(Resident::folder(&node).unwrap(), folder);
        std::fs::write(folder.join("sidecar.txt"), []).unwrap();
        assert!(matches!(
            Resident::prepare(&folders, &node, &folder.join("absent")).await,
            Err(Error::Inventory)
        ));
        assert!(!folders.state.exists());
    }
}
