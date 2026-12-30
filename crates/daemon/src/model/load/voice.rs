//! The load of a copy for voice control (`contracts/compute/voice-models.md`, Section 3): pinned, on this machine
//! only, with no words of an earlier request in the memory of the router.

pub(in crate::model) mod speech;

use std::time::Duration;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::memory::keep::Keep;
use daemon_core::model_work::memory::room::{Load, Room, room};
use daemon_core::model_work::memory::{Held, OnServer};
use daemon_core::model_work::settings::ServerSettings;
use daemon_core::model_work::voice::Job;
use uuid::Uuid;

use super::steps::Ask;
use super::{Loads, OnNode, Shared, at, routers};
use crate::model::address::Jobs;
use crate::model::supervise;

/// The longest wait for a request that runs when voice models stop (CAP-013).
const DRAIN: Duration = Duration::from_secs(60);

/// The copy of voice control, and the stamp of the switch that names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::model) struct Named {
    pub copy: Uuid,
    pub stamp: String,
}

/// How a load of voice control makes room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Entry {
    /// By the rules of a `model_load`.
    First,
    /// As the return of a pin: it unloads nothing.
    Return,
}

impl OnNode {
    /// Takes the keep of the copy; the pin of voice control stays.
    pub(super) fn keep(&mut self, keep: Keep) {
        self.held.keep = Keep {
            pinned: keep.pinned || self.voice,
            ..keep
        };
    }

    fn serves_voice(&self) -> bool {
        self.voice && matches!(self.held.state, OnServer::Ready | OnServer::Active)
    }
}

fn settings() -> ServerSettings {
    ServerSettings {
        context_tokens: Some(4096),
        ..ServerSettings::default()
    }
}

impl Loads {
    /// Each copy that holds memory, with the speech copy.
    pub(super) fn held(&self) -> Vec<Held> {
        let copies = self.copies.values().map(|copy| &copy.held);
        copies.chain(self.speech.held()).cloned().collect()
    }

    pub(super) fn is_voice(&self, copy: Uuid) -> bool {
        self.voice.as_ref().is_some_and(|named| named.copy == copy)
    }

    fn returns(&self, at: &super::At<'_>, ask: &Ask<'_>) -> Result<(), Cause> {
        let load = Load {
            parts: self.on_node(ask, Keep::default(), at)?.held.parts,
        };
        let others: Vec<_> = self
            .held()
            .into_iter()
            .filter(|held| held.copy != ask.copy)
            .collect();
        match room(at.usable, &others, &load, at.now) {
            Room::Load => Ok(()),
            Room::TooLarge => Err(Cause::MemoryShare),
            Room::Busy | Room::Unload(_) => Err(Cause::MemoryBusy),
        }
    }
}

impl Shared {
    /// Names the copy of voice control, so that no other load of it leaves this machine.
    pub(in crate::model) async fn name_voice(&self, job: Job, named: Option<Named>) {
        let mut loads = self.for_order().await;
        match job {
            Job::Speech => loads.speech.named = named,
            Job::Choice => loads.voice = named,
        }
    }

    pub(in crate::model) async fn named_voice(&self, job: Job) -> Option<Named> {
        let loads = self.for_order().await;
        match job {
            Job::Speech => loads.speech.named.clone(),
            Job::Choice => loads.voice.clone(),
        }
    }

    /// The load that voice control made still holds.
    pub(in crate::model) async fn serves_voice(&self, copy: Uuid) -> bool {
        let loads = self.loads.lock().await;
        loads.copies.get(&copy).is_some_and(OnNode::serves_voice)
    }

    /// Loads `copy` on `server` with at most `share` percent of the memory.
    ///
    /// # Errors
    /// The cause of a `model_load`; `memory_busy` for a return that would unload a different copy.
    pub(in crate::model) async fn load_voice(
        &self,
        servers: &supervise::Shared,
        (server, copy): (Uuid, Uuid),
        (share, entry): (u8, Entry),
    ) -> Result<(), Cause> {
        let routers = routers(servers).await;
        let mut loads = self.for_load().await?;
        let memory = loads.budget(share).await;
        let at = at(&routers, &memory);
        let settings = settings();
        let ask = Ask {
            server,
            copy,
            settings: &settings,
            reserve_bytes: None,
            keep: None,
            voice: true,
        };
        if entry == Entry::Return {
            loads.returns(&at, &ask)?;
        }
        loads.load(&at, &ask).await
    }

    /// Unloads the copy that voice control loaded, after the request that runs; a copy that the hub pinned waits
    /// for its return by the rules of the hub. `false` when the router did not confirm the unload.
    pub(in crate::model) async fn end_voice(
        &self,
        servers: &supervise::Shared,
        copy: Uuid,
    ) -> bool {
        let end = tokio::time::Instant::now() + DRAIN;
        loop {
            let routers = routers(servers).await;
            let memory = super::usable(1.0);
            let at = at(&routers, &memory);
            let mut loads = self.for_order().await;
            loads.observe(&at).await;
            let state = loads
                .copies
                .get(&copy)
                .filter(|on_node| on_node.voice)
                .map(|on_node| on_node.held.state);
            match state {
                None => return true,
                Some(OnServer::Active) if tokio::time::Instant::now() < end => {}
                Some(_) => return loads.unload_one(&at, copy, true).await,
            }
            drop(loads);
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }

    /// Publishes the state of voice control; `serving` is the server and the choice copy that passed each check.
    pub(in crate::model) async fn publish_voice(
        &self,
        servers: &supervise::Shared,
        jobs: Jobs,
        serving: Option<(Uuid, Uuid)>,
    ) {
        let routers = routers(servers).await;
        let loads = self.loads.lock().await;
        let Some(publication) = &loads.publication else {
            return;
        };
        let serving = serving.and_then(|(server, copy)| {
            let router = routers.get(&server)?;
            loads.copies.get(&copy).filter(|on| on.serves_voice())?;
            Some((server, router.key.as_str(), copy))
        });
        publication.voice(jobs, serving, loads.speech.run());
    }
}
