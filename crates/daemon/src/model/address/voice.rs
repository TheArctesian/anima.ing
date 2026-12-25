//! The file `voice.json`: where the voice program finds each model of voice control.

use chrono::Utc;
use daemon_core::model_work::voice::published::{FILE, Reason, State, VERSION};
use serde::Serialize;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{Publication, Published, PublishedCopy, Server, Tree, key};

/// The state of each job of voice control on this machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) struct Jobs {
    pub speech: State,
    pub choice: State,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Voice {
    jobs: Jobs,
    /// The one load of the choice copy that was checked. A later load of the same copy has a different generation.
    checked: Option<Uuid>,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            jobs: Jobs {
                speech: State::Off,
                choice: State::Off,
            },
            checked: None,
        }
    }
}

#[derive(Serialize)]
struct Document<'a> {
    version: u8,
    device: Uuid,
    written: chrono::DateTime<Utc>,
    speech: Job<'a>,
    choice: Job<'a>,
}

#[derive(Serialize)]
struct Job<'a> {
    state: &'static str,
    reason: Option<Reason>,
    server: Option<Address<'a>>,
}

#[derive(Serialize)]
struct Address<'a> {
    copy: Uuid,
    runtime: &'static str,
    port: u16,
    #[serde(serialize_with = "key")]
    key: Zeroizing<String>,
    tree: &'a Tree,
}

impl<'a> Job<'a> {
    fn of(state: State, address: Option<Address<'a>>) -> Self {
        // A model that lost its server is not ready, also before the keeper sees it.
        let state = if state == State::Ready && address.is_none() {
            State::Loading
        } else {
            state
        };
        Self {
            state: state.word(),
            reason: state.reason(),
            server: address.filter(|_| state == State::Ready),
        }
    }
}

fn serving(server: &Server, generation: Uuid) -> Option<&PublishedCopy> {
    server
        .copies
        .iter()
        .find(|copy| copy.generation == generation && matches!(copy.load, "ready" | "active"))
}

impl Published {
    pub(super) fn write_voice(&self) -> std::io::Result<()> {
        let choice = self.voice.checked.and_then(|generation| {
            self.servers.values().find_map(|server| {
                let copy = serving(server, generation)?;
                Some(Address {
                    copy: copy.copy,
                    runtime: server.runtime,
                    port: server.port,
                    key: server.key.clone(),
                    tree: &server.tree,
                })
            })
        });
        let document = Document {
            version: VERSION,
            device: self.device,
            written: Utc::now(),
            speech: Job::of(self.voice.jobs.speech, None),
            choice: Job::of(self.voice.jobs.choice, choice),
        };
        let bytes = Zeroizing::new(serde_json::to_vec(&document)?);
        self.path.publish(FILE, bytes.as_slice())
    }
}

impl Publication {
    /// Publishes the state of each job. `serving` names the server, its key and the copy that was checked; the
    /// address goes out only while that same load holds.
    pub(in crate::model) fn voice(&self, jobs: Jobs, serving: Option<(Uuid, &str, Uuid)>) {
        let changed = {
            let mut held = self.held();
            let checked = serving.and_then(|(server, key, copy)| {
                let server = held.servers.get(&server)?;
                let copy = server.copies.iter().find(|held| held.copy == copy)?;
                (server.key.as_str() == key).then_some(copy.generation)
            });
            let next = super::voice::Voice { jobs, checked };
            let changed = held.voice != next;
            held.voice = next;
            changed
        };
        if changed {
            self.change(|_| true);
        }
    }
}
