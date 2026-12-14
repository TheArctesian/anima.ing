//! Automatic discovery uses only installed releases. An explicit file always
//! takes precedence, including an unreadable, disabled or invalid file.
use super::{Binary, Config, GIB, Home, Node, Offer, RELEASE, config, machine_files, worker};
use daemon_core::model_work::{
    names::{Backend, Runtime},
    releases::Release,
};
use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket},
    path::PathBuf,
    time::Duration,
};
use uuid::Uuid;

pub(super) enum Mode {
    Ready(Config),
    Metal(PathBuf),
}

fn automatic(home: &Home) -> bool {
    matches!(machine_files::read(home.dir(), "model-pool.json"), Ok(None))
        && machine_files::settings(home.dir()).is_ok_and(|s| !s.sandbox)
}

pub(super) fn allowed(home: &Home, cfg: &Config) -> bool {
    if cfg.peer.is_nil() {
        automatic(home)
    } else {
        config(home).as_ref() == Some(cfg)
    }
}

fn route() -> Option<SocketAddrV4> {
    // UDP connect selects a route without sending a packet. Bind TLS only
    // on its private interface. The raw worker has its own loopback socket.
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    let SocketAddr::V4(local) = socket.local_addr().ok()? else {
        return None;
    };
    if !local.ip().is_private() {
        return None;
    }
    let listener = std::net::TcpListener::bind((*local.ip(), 0)).ok()?;
    Some(SocketAddrV4::new(
        *local.ip(),
        listener.local_addr().ok()?.port(),
    ))
}

fn discovered(endpoint: SocketAddrV4, worker: Option<Binary>) -> Config {
    Config {
        peer: Uuid::nil(),
        endpoint,
        max_bytes: u64::MAX,
        worker,
    }
}

impl Mode {
    pub(super) fn read(node: &Node, home: &Home) -> Option<Self> {
        if !automatic(home) {
            return config(home)
                .filter(|c| c.peer != node.device)
                .map(Self::Ready);
        }
        let backend = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            Backend::Cuda
        } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            Backend::Metal
        } else {
            return None;
        };
        let release = Release {
            runtime: Runtime::LlamaServer,
            backend,
            version: RELEASE.to_owned(),
        };
        let entry = node
            .sources
            .find(&release, node.os.as_str(), node.architecture.as_str())
            .ok()?;
        if backend == Backend::Cuda {
            return Some(Self::Ready(discovered(
                SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0),
                None,
            )));
        }
        let program = node.folders.release(&release).join(&entry.program);
        Some(Self::Metal(program.parent()?.join("ggml-rpc-server")))
    }

    pub(super) async fn wait(self) -> Config {
        let path = match self {
            Self::Ready(cfg) => return cfg,
            Self::Metal(path) => path,
        };
        loop {
            let bin = Binary {
                path: path.clone(),
                sha256: worker::DIGEST.to_owned(),
            };
            if let Ok(Some(cfg)) = tokio::task::spawn_blocking(move || {
                worker::verified(&bin)?;
                Some(discovered(route()?, Some(bin)))
            })
            .await
            {
                return cfg;
            }
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
    }
}

pub(super) async fn advertise(offer: &mut Offer, loads: &super::super::Shared, cfg: &Config) {
    if offer.worker {
        offer.capacity = super::pressure::memory().await.map_or(0, |(_, free)| {
            cfg.max_bytes.min(free.saturating_sub(2 * GIB))
        });
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    if let Ok(state) = loads.loads.try_lock() {
        offer.placement = state.pool.report();
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    let _ = loads;
}
