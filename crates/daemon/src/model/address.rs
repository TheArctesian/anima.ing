//! The model-address server list. Its keys stay in this process and the same-user file.

mod files;
mod placement;
pub(super) use placement::Layout;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use daemon_core::model_work::{address, memory::OnServer};
use serde::Serialize;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::server::Running;

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
enum Tree {
    #[cfg(target_os = "linux")]
    Linux { cgroup: std::path::PathBuf },
    #[cfg(not(target_os = "linux"))]
    Mac { processes: Vec<Process> },
}

#[cfg(not(target_os = "linux"))]
#[derive(Clone, PartialEq, Eq, Serialize)]
struct Process {
    pid: i32,
    started: String,
}

impl Tree {
    fn of(running: &Running) -> Option<Self> {
        if !running.known.contains(&running.leader) {
            return None;
        }
        #[cfg(target_os = "linux")]
        {
            let cgroup = running.cgroup.as_ref()?.clone();
            Some(Self::Linux { cgroup })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let mut processes: Vec<Process> = running
                .known
                .iter()
                .map(|identity| Process {
                    pid: identity.pid,
                    started: identity.start.clone(),
                })
                .collect();
            processes.sort_unstable_by_key(|identity| identity.pid);
            Some(Self::Mac { processes })
        }
    }
}

#[derive(PartialEq, Eq, Serialize)]
pub(super) struct Server {
    #[serde(rename = "server")]
    id: Uuid,
    runtime: &'static str,
    #[serde(rename = "modelId", skip_serializing_if = "Option::is_none")]
    pub(super) model_id: Option<String>,
    #[serde(skip)]
    worker: Option<Box<Server>>,
    #[serde(skip)]
    pub(super) release: String,
    #[serde(skip)]
    pub(super) backend: String,
    port: u16,
    #[serde(serialize_with = "key")]
    key: Zeroizing<String>,
    tree: Tree,
    copies: Vec<PublishedCopy>,
}

fn key<S: serde::Serializer>(text: &str, into: S) -> Result<S::Ok, S::Error> {
    into.serialize_str(text)
}

impl Server {
    pub(super) fn verified(
        id: Uuid,
        runtime: &'static str,
        port: u16,
        running: &Running,
    ) -> Option<Self> {
        if !super::server::PORTS.contains(&port) || !running.listener_verified {
            return None;
        }
        Some(Self {
            id,
            runtime,
            model_id: None,
            worker: None,
            release: String::new(),
            backend: String::new(),
            port,
            key: running.key.clone(),
            tree: Tree::of(running)?,
            copies: Vec::new(),
        })
    }
}

#[derive(Clone, PartialEq, Eq, Serialize)]
struct PublishedCopy {
    copy: Uuid,
    load: &'static str,
    #[serde(skip)]
    generation: Uuid,
    #[serde(skip)]
    layout: Option<Layout>,
}

#[derive(Serialize)]
struct List<'a> {
    version: u8,
    device: Uuid,
    written: DateTime<Utc>,
    servers: Vec<&'a Server>,
}

#[derive(Clone)]
pub(crate) struct Publication(Arc<Mutex<Published>>);

struct Published {
    path: files::Place,
    device: Uuid,
    servers: BTreeMap<Uuid, Server>,
    pending: bool,
}

impl Publication {
    pub(crate) fn locate(
        home: &std::path::Path,
        device: Uuid,
        env: impl Fn(&str) -> Option<String>,
    ) -> Option<Self> {
        Some(Self(Arc::new(Mutex::new(Published {
            path: files::Place::locate(home, env)?,
            device,
            servers: BTreeMap::new(),
            pending: true,
        }))))
    }

    /// The empty list precedes the sweep and the first claim. It is also written at shutdown.
    pub(crate) fn clear(&self) {
        self.change(|servers| {
            servers.clear();
            true
        });
    }

    pub(super) fn retry(&self) {
        self.change(|_| false);
    }

    pub(super) fn server(&self, id: Uuid, next: Option<Server>) {
        self.change(|servers| {
            let Some(mut next) = next else {
                return servers.remove(&id).is_some();
            };
            if let Some(before) = servers.get_mut(&id)
                && before.key == next.key
                && before.port == next.port
            {
                if next.runtime == before.runtime && next.tree == before.tree {
                    return false;
                }
                next.worker = before.worker.take();
                next.copies = std::mem::take(&mut before.copies);
            }
            servers.insert(id, next);
            true
        });
    }

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    pub(super) fn worker(&self, (id, key): (Uuid, &str), copy: Uuid, mut entry: Server) -> bool {
        let mut accepted = false;
        self.change(|servers| {
            let Some(parent) = servers
                .get_mut(&id)
                .filter(|s| s.key.as_str() == key && s.copies.is_empty())
            else {
                return false;
            };
            entry.copies.push(PublishedCopy {
                copy,
                load: "ready",
                generation: Uuid::now_v7(),
                layout: Some(Layout {
                    context: Some(4096),
                    layers: None,
                }),
            });
            parent.worker = Some(Box::new(entry));
            accepted = true;
            true
        });
        accepted
    }

    /// Identify the router generation by the key used for the observed copy state.
    pub(super) fn load(&self, (server, key): (Uuid, &str), copy: Uuid, load: OnServer) {
        self.placed((server, key), copy, (load, None));
    }
    pub(super) fn placed(
        &self,
        (server, key): (Uuid, &str),
        copy: Uuid,
        (load, layout): (OnServer, Option<Layout>),
    ) {
        self.change(|servers| {
            let Some(server) = servers
                .get_mut(&server)
                .filter(|server| server.key.as_str() == key)
            else {
                return false;
            };
            let server = match &mut server.worker {
                Some(worker) if worker.copies.iter().any(|c| c.copy == copy) => worker.as_mut(),
                Some(_) => return false,
                None => server,
            };
            let load = load.as_str();
            match server.copies.binary_search_by_key(&copy, |held| held.copy) {
                Ok(index) => {
                    let c = &mut server.copies[index];
                    if c.load == load && layout.is_none_or(|l| c.layout == Some(l)) {
                        return false;
                    }
                    if layout.is_some() && server.model_id.is_none() {
                        c.layout = layout;
                    }
                    c.load = load;
                }
                Err(index) => server.copies.insert(
                    index,
                    PublishedCopy {
                        copy,
                        load,
                        generation: Uuid::now_v7(),
                        layout,
                    },
                ),
            }
            true
        });
    }

    pub(super) fn forget(&self, server: Uuid, copy: Uuid) {
        self.change(|servers| {
            let Some(server) = servers.get_mut(&server) else {
                return false;
            };
            if server
                .worker
                .as_ref()
                .is_some_and(|w| w.copies.iter().any(|c| c.copy == copy))
            {
                server.worker = None;
                return true;
            }
            let Ok(index) = server.copies.binary_search_by_key(&copy, |held| held.copy) else {
                return false;
            };
            server.copies.remove(index);
            true
        });
    }

    fn change(&self, edit: impl FnOnce(&mut BTreeMap<Uuid, Server>) -> bool) {
        let mut held = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let changed = edit(&mut held.servers);
        held.pending |= changed;
        if held.pending {
            match held.write() {
                Ok(()) => held.pending = false,
                Err(error) => crate::report::model_folder_failed(&error),
            }
        }
    }
}

impl Published {
    fn write(&self) -> std::io::Result<()> {
        let visible = || {
            self.servers
                .values()
                .map(|s| s.worker.as_deref().unwrap_or(s))
        };
        let copies: usize = visible().map(|server| server.copies.len()).sum();
        let servers = if self.servers.len() <= address::MAX_SERVERS && copies <= address::MAX_COPIES
        {
            visible().collect()
        } else {
            Vec::new()
        };
        let mut list = List {
            version: address::VERSION,
            device: self.device,
            written: Utc::now(),
            servers,
        };
        let mut bytes = Zeroizing::new(serde_json::to_vec(&list)?);
        if bytes.len() > address::MAX_BYTES {
            list.servers.clear();
            bytes = Zeroizing::new(serde_json::to_vec(&list)?);
        }
        // Legacy readers refuse extra members in servers.json. A separate,
        // timestamp-bound file carries no keys and cannot authorize a route.
        if let Err(error) = placement::write(&self.path, &list) {
            crate::report::model_folder_failed(&error);
        }
        self.path.write(bytes.as_slice())
    }
}
