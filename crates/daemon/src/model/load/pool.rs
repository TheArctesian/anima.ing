//! Device-authorized model pooling. The hub pairs identities, never RPC traffic.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod client;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod controller;
mod discovery;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod history;
mod identity;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod planner;
mod pressure;
mod worker;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(super) use controller::Placements;

use crate::{
    config::home::Home,
    hub::answer::Answer,
    model::{cycle::Node, machine_files},
    runtime::model_work::{Hub, switch_on},
};
use daemon_core::model_work::memory::pool::{Lease, Offer, RELEASE, TTL};
use serde::Deserialize;
use std::{
    net::SocketAddrV4,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{sync::watch, task::JoinHandle};
use uuid::Uuid;

const GIB: u64 = 1 << 30;
const PING: usize = 16_384;
const PROBE: usize = 1 << 20;
const NAME: &str = "pool.anima.invalid";
#[derive(Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Config {
    peer: Uuid,
    endpoint: SocketAddrV4,
    max_bytes: u64,
    worker: Option<Binary>,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Binary {
    path: PathBuf,
    sha256: String,
}

fn config(home: &Home) -> Option<Config> {
    let text = machine_files::read(home.dir(), "model-pool.json").ok()??;
    let cfg: Config = serde_json::from_str(&text).ok()?;
    (cfg.endpoint.ip().is_private()
        && cfg.endpoint.port() >= 1024
        && cfg.max_bytes >= GIB
        && !cfg.peer.is_nil()
        && !machine_files::settings(home.dir()).ok()?.sandbox)
        .then_some(cfg)
}

struct Access {
    lease: Lease,
    until: Instant,
}
#[derive(Clone)]
pub(in crate::model::load) struct Peer {
    config: Config,
    id: Arc<identity::Identity>,
    access: watch::Receiver<Option<Access>>,
}

impl Peer {
    fn lease(&self) -> Option<Lease> {
        let guard = self.access.borrow();
        let entry = guard.as_ref()?;
        (entry.until > Instant::now() && self.access.has_changed().is_ok())
            .then(|| entry.lease.clone())
    }

    fn live(&self, lease: &Lease) -> bool {
        self.lease().is_some_and(|next| {
            next.peer == lease.peer
                && next.endpoint == lease.endpoint
                && next.certificate == lease.certificate
                && next.share >= lease.share
        })
    }
}

pub(crate) fn begin(
    node: &Node,
    hub: Hub,
    home: Home,
    halt: watch::Receiver<bool>,
) -> Option<JoinHandle<()>> {
    if node.settings.sandbox {
        return None;
    }
    let mode = discovery::Mode::read(node, &home)?;
    let dirs = (node.folders.clone(), node.launcher.clone());
    let loads = node.loads.clone();
    Some(tokio::spawn(async move {
        let mut stop = halt.clone();
        let cfg = tokio::select! {
            _=stop.changed()=>return,
            cfg=mode.wait()=>cfg,
        };
        let Some(id) = identity::Identity::new() else {
            return;
        };
        let (tx, access) = watch::channel(None);
        let peer = Peer {
            config: cfg.clone(),
            id: Arc::new(id),
            access,
        };
        let offer = Offer {
            peer: cfg.peer,
            worker: cfg.worker.is_some(),
            release: RELEASE.to_owned(),
            certificate: peer.id.der.clone(),
            endpoint: cfg.worker.as_ref().map(|_| cfg.endpoint),
            capacity: 0,
            placement: None,
        };
        let shared = loads.clone();
        let serve = async move {
            if peer.config.worker.is_some() {
                worker::serve(peer, dirs, loads).await;
            } else {
                #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
                {
                    loads.for_order().await.pool.peer = Some(peer);
                }
                std::future::pending::<()>().await;
            }
        };
        tokio::select! {
            ()=serve=>{},
            ()=renew((home,hub),(cfg,offer,shared),tx,halt)=>{},
        }
    }))
}

async fn renew(
    (home, hub): (Home, Hub),
    (cfg, mut offer, loads): (Config, Offer, Arc<super::Shared>),
    tx: watch::Sender<Option<Access>>,
    mut halt: watch::Receiver<bool>,
) {
    let mut ticks = tokio::time::interval(Duration::from_secs(8));
    loop {
        tokio::select! {
            _=halt.changed()=>return,
            _=ticks.tick()=>{}
        }
        if !switch_on(&home) || !discovery::allowed(&home, &cfg) {
            tx.send_replace(None);
            continue;
        }
        discovery::advertise(&mut offer, &loads, &cfg).await;
        let until = Instant::now() + Duration::from_secs(TTL);
        let tokens = hub.tokens.clone();
        let Ok(Ok(Some(token))) = tokio::task::spawn_blocking(move || tokens.load()).await else {
            tx.send_replace(None);
            continue;
        };
        if token.hub != hub.origin {
            return;
        }
        let reply = tokio::select! {
            _=halt.changed()=>return,
            reply=hub.client.pool_lease(&token.token,&offer)=>reply
        };
        match reply {
            Answer::Accepted(Some(lease))
                if (1..=100).contains(&lease.share)
                    && (lease.peer == cfg.peer || cfg.peer.is_nil() || lease.peer.is_nil()) =>
            {
                tx.send_replace(Some(Access { lease, until }));
            }
            Answer::Failed(_) => {} // A transient failure cannot extend the deadline.
            _ => {
                tx.send_replace(None);
            }
        }
    }
}

#[cfg(all(test, target_os = "linux", target_arch = "x86_64"))]
mod tests;
