//! The loads of the copies of the node (K11 Section 11.1, FIT-020 to FIT-025; task L1-16): room for a load, the
//! unload of idle copies, the pin and its return, and the keep files. The rules are in
//! `daemon_core::model_work::memory`; this module does the I/O.
//!
//! One lock holds all of it, so the node does one load at a time on all its memories (stricter than one load at a
//! time on each memory). A `model_load` that waits sets `waiting`, and a return that runs gives way.

pub mod files;
mod kept;
pub mod measure;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod offload;
mod orders;
mod plan;
pub(crate) mod pool;
pub mod probe;
#[cfg(target_os = "linux")]
mod ram;
pub mod router;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(in crate::model) mod runners;
mod steps;
mod tick;
pub(in crate::model) mod voice;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::folders::Folders;
use daemon_core::model_work::memory::keep::Kept;
use daemon_core::model_work::memory::room::Usable;
use daemon_core::model_work::memory::{Held, Memory, OnServer, reserved_on};
use daemon_core::model_work::order::Parameters;
use daemon_core::model_work::settings::ServerSettings;
use serde_json::{Value, json};
use uuid::Uuid;

pub use router::Router;

use super::address::Publication;
use super::supervise::{self, ServerState};
pub use steps::Ask;

/// The most entries of `models` of a server, and of `displaced` of a memory.
const MAX_LISTED: usize = 16;

/// A copy that holds a reservation, on one server.
#[derive(Clone, Debug)]
pub struct OnNode {
    pub held: Held,
    pub server: Uuid,
    pub model: PathBuf,
    pub projector: Option<PathBuf>,
    pub settings: ServerSettings,
    /// The last `n_decode_total` of the copy: a change is a request.
    pub decodes: u64,
    pub fit: Option<daemon_core::model_work::router::Fit>,
    /// The load drafts with the head in the model file.
    pub draft_head: bool,
    /// Voice control loaded it: checked files, only on this machine, and a router that keeps no prompt.
    pub voice: bool,
}

pub struct Loads {
    lending: std::sync::Arc<AtomicBool>,
    policy_share: u8,
    /// The copy of voice control while its switch is on, loaded or not.
    voice: Option<voice::Named>,
    speech: voice::speech::Speech,
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    pool: pool::Placements,
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    trials: runners::Trials,
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    cuda: BTreeMap<Uuid, PathBuf>,
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    vulkan: std::collections::BTreeSet<Uuid>,
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    resident: Option<super::magnitude::Resident>,
    copies: BTreeMap<Uuid, OnNode>,
    kept: BTreeMap<Uuid, Kept>,
    busy_at: BTreeMap<Memory, u64>,
    folders: Folders,
    publication: Option<Publication>,
}

/// The loads of the node, shared by the claims and the 15-second check.
pub struct Shared {
    pub loads: tokio::sync::Mutex<Loads>,
    /// A `model_load` waits for the lock.
    pub waiting: AtomicBool,
    /// The switch is on and the device policy permits model work (Section 3): a return may run.
    pub permitted: AtomicBool,
    /// Held by each step that starts or stops a server or changes its copies: an order of the hub, or voice control.
    pub(in crate::model) steps: tokio::sync::Mutex<()>,
}

/// The servers of the node that the daemon can reach now, by server.
pub type Routers = BTreeMap<Uuid, Router>;

/// The node at the time of one step: its servers, its usable memory and the clock.
pub struct At<'a> {
    pub routers: &'a Routers,
    pub usable: &'a Usable,
    pub now: u64,
}

/// The clock of the loads: Unix seconds, so that a keep file holds its times across a restart.
#[must_use]
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(super) use plan::available;
pub use plan::usable;

impl Shared {
    #[must_use]
    pub fn open(folders: Folders) -> Self {
        Self {
            loads: tokio::sync::Mutex::new(Loads::open(folders)),
            waiting: AtomicBool::new(false),
            permitted: AtomicBool::new(false),
            steps: tokio::sync::Mutex::new(()),
        }
    }

    pub(crate) fn publishing(mut self, publication: Option<Publication>) -> Self {
        self.loads.get_mut().publication = publication;
        self
    }

    /// The lock for a `model_load`: a return that runs gives way.
    ///
    /// # Errors
    /// `memory_busy` after [`router::WAIT_SECONDS`].
    pub async fn for_load(&self) -> Result<tokio::sync::MutexGuard<'_, Loads>, Cause> {
        self.waiting.store(true, Ordering::SeqCst);
        let wait = Duration::from_secs(router::WAIT_SECONDS);
        let lock = tokio::time::timeout(wait, self.loads.lock()).await;
        self.waiting.store(false, Ordering::SeqCst);
        lock.map_err(|_| Cause::MemoryBusy)
    }

    /// The lock for an order that is not a `model_load`: a return that runs gives way, and the order waits for it
    /// with no limit, because it only frees memory or changes a keep.
    pub async fn for_order(&self) -> tokio::sync::MutexGuard<'_, Loads> {
        self.waiting.store(true, Ordering::SeqCst);
        let lock = self.loads.lock().await;
        self.waiting.store(false, Ordering::SeqCst);
        lock
    }

    /// `model_load`, `model_unload` and `model_keep`; `None` for an other order.
    pub async fn run(
        &self,
        parameters: &Parameters,
        servers: &supervise::Shared,
    ) -> Option<Result<(), Cause>> {
        if !matches!(
            parameters,
            Parameters::Load { .. } | Parameters::Unload { .. } | Parameters::Keep { .. }
        ) {
            return None;
        }
        let routers = routers(servers).await;
        Some(self.run_with(parameters, &routers).await)
    }

    /// [`Self::run`] on the servers `routers`.
    ///
    /// # Errors
    /// The cause of Section 5; `type_unknown` for an order that is not of the loads.
    pub async fn run_with(&self, parameters: &Parameters, routers: &Routers) -> Result<(), Cause> {
        let memory = usable(1.0);
        match parameters {
            Parameters::Load {
                server,
                automatic_share,
                copy,
                settings,
                reserve_bytes,
                keep,
            } => {
                let ask = Ask {
                    server: *server,
                    copy: *copy,
                    settings,
                    reserve_bytes: *reserve_bytes,
                    keep: *keep,
                    voice: false,
                };
                let mut loads = self.for_load().await?;
                if let Some(share) = automatic_share {
                    loads.policy_share = *share;
                }
                let memory = loads.budget(loads.policy_share).await;
                #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
                if automatic_share.is_some() {
                    return loads.managed(&at(routers, &memory), &ask).await;
                }
                loads.load(&at(routers, &memory), &ask).await
            }
            Parameters::Unload { server, copy } => {
                let mut loads = self.for_order().await;
                loads.unload(&at(routers, &memory), *server, *copy).await
            }
            Parameters::Keep { copy, keep } => self.for_order().await.keep(*copy, *keep),
            _ => Err(Cause::TypeUnknown),
        }
    }

    /// The 15-second work.
    pub async fn tick(&self, servers: &supervise::Shared) {
        let routers = routers(servers).await;
        self.tick_with(&routers).await;
    }

    /// [`Self::tick`] on the servers `routers`; nothing while an order holds the lock.
    pub async fn tick_with(&self, routers: &Routers) {
        let Ok(mut loads) = self.loads.try_lock() else {
            return;
        };
        let permitted = self.permitted.load(Ordering::SeqCst);
        let memory = loads.budget(loads.policy_share).await;
        loads
            .tick(&at(routers, &memory), permitted, &self.waiting)
            .await;
    }

    /// The members `models` of each server and `memory` (Section 11.1); `None` when the lock does not come in a
    /// few seconds.
    pub async fn report(
        &self,
        usable: &Usable,
    ) -> Option<(BTreeMap<Uuid, Vec<Value>>, Vec<Value>)> {
        let loads = tokio::time::timeout(Duration::from_secs(5), self.loads.lock())
            .await
            .ok()?;
        let mut available = loads.budget(loads.policy_share).await;
        for (&memory, &cap) in usable {
            available
                .entry(memory)
                .and_modify(|budget| *budget = (*budget).min(cap))
                .or_insert(cap);
        }
        Some((loads.models(now()), loads.memory(&available)))
    }
}

fn at<'a>(routers: &'a Routers, usable: &'a Usable) -> At<'a> {
    At {
        routers,
        usable,
        now: now(),
    }
}

/// The servers that are `ready` in router mode, as the daemon reaches them now; the lock of the servers is held
/// only to read them.
pub async fn routers(servers: &supervise::Shared) -> Routers {
    let servers = servers.lock().await;
    servers
        .map
        .iter()
        .filter(|(_, server)| {
            server.state == ServerState::Ready && server.runtime == "llama_server"
        })
        .filter_map(|(id, server)| {
            let (running, port) = server.running.as_ref()?;
            Some((*id, Router::new(*port, running.key.clone())?))
        })
        .collect()
}

impl Loads {
    fn open(folders: Folders) -> Self {
        let kept = kept::open(&folders.state);
        Self {
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            cuda: BTreeMap::new(),
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            vulkan: std::collections::BTreeSet::new(),
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            resident: None,
            copies: BTreeMap::new(),
            kept,
            busy_at: BTreeMap::new(),
            lending: std::sync::Arc::new(AtomicBool::new(false)),
            policy_share: 100,
            voice: None,
            speech: voice::speech::Speech::default(),
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            pool: pool::Placements::default(),
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            trials: runners::Trials::default(),
            folders,
            publication: None,
        }
    }

    fn models(&self, now: u64) -> BTreeMap<Uuid, Vec<Value>> {
        let mut by_server: BTreeMap<Uuid, Vec<Value>> = BTreeMap::new();
        for copy in self.copies.values() {
            let held = &copy.held;
            // A voice copy says neither that it works nor when it did: else the hub sees when a person speaks (VOC-034).
            let state = match held.state {
                OnServer::Active if copy.voice => OnServer::Ready,
                state => state,
            };
            let ago = match held.state {
                _ if copy.voice => 0,
                OnServer::Active | OnServer::Loading => 0,
                _ => now.saturating_sub(held.used_at) / 60 * 60,
            };
            let list = by_server.entry(copy.server).or_default();
            if list.len() < MAX_LISTED {
                list.push(json!({
                    "copy": held.copy, "state": state.as_str(), "reservedBytes": held.reserved,
                    "idleSeconds": held.keep.idle_seconds, "pinned": held.keep.pinned, "usedSecondsAgo": ago,
                }));
                #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
                if let Some(worker) = self.resident.as_ref().filter(|w| w.copy == held.copy)
                    && let Some(entry) = list.last_mut()
                {
                    entry["engine"] = json!(worker.engine());
                }
            }
        }
        by_server.extend(self.speech.listed());
        by_server
    }

    fn memory(&self, usable: &Usable) -> Vec<Value> {
        let held = self.held();
        let displaced: Vec<Uuid> = self
            .kept
            .iter()
            .filter(|(_, kept)| kept.displaced && kept.keep.pinned)
            .map(|(copy, _)| *copy)
            .take(MAX_LISTED)
            .collect();
        usable
            .iter()
            .map(|(memory, bytes)| {
                // TODO(L1-5): a displaced copy counts against the memories of its load; with no GPU, that is main.
                let waiting = if *memory == Memory::Main {
                    displaced.clone()
                } else {
                    Vec::new()
                };
                json!({
                    "memory": memory.word(), "usableBytes": bytes,
                    "reservedBytes": reserved_on(&held, *memory), "displaced": waiting,
                })
            })
            .collect()
    }
}
