//! The speech copy among the loads: its memory counts as that of a pinned copy, and its server is its own
//! (`contracts/compute/voice-models.md`, Section 3).

use std::path::Path;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::memory::keep::Keep;
use daemon_core::model_work::memory::room::{Load, Room, room};
use daemon_core::model_work::memory::{Held, Memory, OnServer};
use daemon_core::model_work::names::{Probe, Word as _};
use daemon_core::model_work::router::probe::ProbeOrder;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Entry, Named};
use crate::model::address::SpeechRun;
use crate::model::load::{At, Loads, Shared, at, now, probe, routers};
use crate::model::supervise::{self, ServerState};

/// The memory of a loaded speech model for each byte of its files: 1.2 GB for 0.67 GB, measured, then rounded up.
const MEMORY_FOR_FILES: u64 = 2;

#[derive(Default)]
pub(in crate::model) struct Speech {
    /// The copy of the person while the switch is on, loaded or not.
    pub(super) named: Option<Named>,
    loaded: Option<Loaded>,
}

struct Loaded {
    held: Held,
    /// `None` until the server listens.
    run: Option<SpeechRun>,
    servers: supervise::Shared,
}

impl Speech {
    pub(in crate::model::load) fn held(&self) -> Option<&Held> {
        self.loaded.as_ref().map(|loaded| &loaded.held)
    }

    pub(super) fn run(&self) -> Option<SpeechRun> {
        self.loaded.as_ref().and_then(|loaded| loaded.run.clone())
    }

    /// The entry of the report. It never says that the copy works or when it did (VOC-034).
    pub(in crate::model::load) fn listed(&self) -> Option<(Uuid, Vec<Value>)> {
        let held = self.held()?;
        let entry = json!({
            "copy": held.copy, "state": held.state.as_str(), "reservedBytes": held.reserved,
            "idleSeconds": held.keep.idle_seconds, "pinned": held.keep.pinned, "usedSecondsAgo": 0,
        });
        Some((held.copy, vec![entry]))
    }

    /// Stops the server of `copy` after the request that runs; `false` when this copy is not the speech copy.
    pub(in crate::model::load) async fn end(&mut self, copy: Uuid) -> bool {
        let Some(loaded) = self.loaded.take_if(|loaded| loaded.held.copy == copy) else {
            return false;
        };
        loaded.servers.lock().await.stop(copy).await;
        true
    }

    /// The server went by an order, so its copy holds no memory.
    pub(in crate::model::load) fn stopped(&mut self, server: Uuid) {
        self.loaded.take_if(|loaded| loaded.held.copy == server);
    }
}

impl Loads {
    /// Makes room for the copy by the rules of a `model_load`, or loads nothing.
    async fn room_for_speech(
        &mut self,
        at: &At<'_>,
        held: &Held,
        entry: Entry,
    ) -> Result<(), Cause> {
        self.observe(at).await;
        let load = Load {
            parts: held.parts.clone(),
        };
        let free = match room(at.usable, &self.held(), &load, at.now) {
            Room::Load => return Ok(()),
            Room::Unload(copies) if entry == Entry::First => copies,
            Room::Unload(_) | Room::Busy => return Err(Cause::MemoryBusy),
            Room::TooLarge => return Err(Cause::MemoryShare),
        };
        for copy in free {
            if !self.unload_one(at, copy, true).await {
                return Err(Cause::MemoryBusy);
            }
        }
        Ok(())
    }
}

/// The key of the server of `copy` while it is ready.
async fn run_of(servers: &supervise::Shared, copy: Uuid) -> Option<SpeechRun> {
    let servers = servers.lock().await;
    let server = servers.map.get(&copy)?;
    let (running, _) = server
        .running
        .as_ref()
        .filter(|_| server.state == ServerState::Ready)?;
    Some(SpeechRun {
        copy,
        key: running.key.clone(),
    })
}

impl Shared {
    /// Keeps memory for `copy`, then runs `start`, which starts its server.
    ///
    /// # Errors
    /// The cause of a `model_load` or of `start`; `memory_busy` for a return that would unload a different copy.
    pub(in crate::model) async fn load_speech(
        &self,
        servers: &supervise::Shared,
        (copy, share, entry): (Uuid, u8, Entry),
        start: impl Future<Output = Result<(), Cause>>,
    ) -> Result<(), Cause> {
        let routers = routers(servers).await;
        let mut loads = self.for_load().await?;
        loads.speech.end(copy).await;
        let memory = loads.budget(share).await;
        let files = crate::model::pull::bytes_of(&loads.folders.models, copy);
        let reserved = files.saturating_mul(MEMORY_FOR_FILES);
        let held = Held {
            copy,
            state: OnServer::Loading,
            reserved,
            parts: vec![(Memory::Main, reserved)],
            keep: Keep {
                pinned: true,
                ..Keep::default()
            },
            used_at: now(),
            returned_unused: false,
        };
        loads
            .room_for_speech(&at(&routers, &memory), &held, entry)
            .await?;
        loads.speech.loaded = Some(Loaded {
            held,
            run: None,
            servers: servers.clone(),
        });
        let run = match start.await {
            Ok(()) => run_of(servers, copy).await.ok_or(Cause::StartFailed),
            Err(cause) => Err(cause),
        };
        match (run, &mut loads.speech.loaded) {
            (Ok(run), Some(loaded)) => {
                loaded.run = Some(run);
                loaded.held.state = OnServer::Ready;
                loaded.held.used_at = now();
                Ok(())
            }
            (run, _) => {
                loads.speech.end(copy).await;
                Err(run.err().unwrap_or(Cause::StartFailed))
            }
        }
    }

    /// The run that was checked still holds: a server that started again by itself is a different one.
    pub(in crate::model) async fn serves_speech(
        &self,
        servers: &supervise::Shared,
        copy: Uuid,
    ) -> bool {
        let Some(checked) = self.loads.lock().await.speech.run() else {
            return false;
        };
        run_of(servers, copy)
            .await
            .is_some_and(|run| run == checked)
    }

    pub(in crate::model) async fn end_speech(&self, copy: Uuid) {
        self.for_order().await.speech.end(copy).await;
    }

    /// The probe `speech_short`. It holds the loads, so that no unload takes the copy away from it.
    ///
    /// # Errors
    /// `copy_not_ready`, `listener` when the port is not that of the server, and `probe_failed`.
    pub(in crate::model) async fn probe_speech(
        &self,
        servers: &supervise::Shared,
        program: &Path,
        copy: Uuid,
    ) -> Result<(), Cause> {
        let loads = self.for_order().await;
        let run = loads.speech.run().filter(|run| run.copy == copy);
        let run = run.ok_or(Cause::CopyNotReady)?;
        let port = servers.lock().await.owned_port(copy).await;
        let order = ProbeOrder {
            port: port.ok_or(Cause::Listener)?,
            key: run.key.as_str().to_owned(),
            copy,
            probe: Probe::SpeechShort.as_str().to_owned(),
            parent: std::process::id(),
        };
        probe::measure(program, &order).await
    }
}
