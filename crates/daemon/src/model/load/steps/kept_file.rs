//! The file that the node keeps for a copy, after each step that changes it.

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::memory::Memory;
use daemon_core::model_work::memory::keep::{Keep, Kept};
use daemon_core::model_work::memory::returns::Displaced;
use daemon_core::model_work::memory::room::Load;
use daemon_core::model_work::settings;
use uuid::Uuid;

use super::{Ask, Loads};
use crate::model::load::kept;

impl Loads {
    pub(in crate::model::load) fn save(&self, copy: Uuid) -> Result<(), Cause> {
        self.kept
            .get(&copy)
            .map_or(Ok(()), |kept| kept::write(&self.folders.state, copy, kept))
    }

    /// Marks a pinned copy that lost its memory, so that it waits for its return; a mark soon after its last
    /// return waits longer.
    pub(in crate::model::load) fn mark_displaced(
        &mut self,
        copy: Uuid,
        parts: Vec<(Memory, u64)>,
        now: u64,
    ) {
        // The pin of voice control is not the keep of the copy, and voice control does its own return.
        let Some(kept) = self.kept.get_mut(&copy).filter(|kept| kept.keep.pinned) else {
            return;
        };
        let last = kept.returned_at.map(|at| (at, kept.interval));
        let mark = Displaced::new(copy, Load { parts }, last, now);
        kept.displaced = true;
        kept.interval = mark.interval;
        let _ = self.save(copy);
    }

    /// The keep after a load: its keep, and, when the node keeps a file for the copy, its server, its settings and
    /// no mark.
    pub(super) fn kept_after(
        &mut self,
        ask: &Ask<'_>,
        keep: Keep,
        writes: bool,
    ) -> Result<(), Cause> {
        if let Some(on_node) = self.copies.get_mut(&ask.copy) {
            on_node.keep(keep);
        }
        // Voice control has settings of its own; the file keeps those of the hub.
        if !writes || ask.voice {
            return Ok(());
        }
        let kept = self.kept.entry(ask.copy).or_insert_with(|| Kept::new(keep));
        kept.keep = keep;
        kept.displaced = false;
        kept.server = Some(ask.server);
        kept.settings = settings::to_json(ask.settings);
        kept.reserve_bytes = ask.reserve_bytes;
        self.save(ask.copy)
    }
}
