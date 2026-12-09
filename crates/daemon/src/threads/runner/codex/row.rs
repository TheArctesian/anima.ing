//! Recreate Codex settings from the runner's persisted thread row.
use agent_threads::{
    control::ThreadRow,
    drive::{Effort, KeptFolder, Model, Program},
};

use super::{Codex, ResumeRefused};

impl Codex {
    /// The Codex calls of a thread of Codex.
    /// Its sandbox keeps the folder of the daemon read-only when the folder of the thread holds it
    /// (THR-041).
    pub(in crate::threads::runner) fn for_row(
        row: &ThreadRow,
        effort: Option<Effort>,
        daemon: &std::path::Path,
    ) -> Option<Self> {
        (row.program == Program::Codex).then(|| {
            let model = row.model.as_deref().and_then(|name| Model::new(name).ok());
            let mut codex = Self::new(row.folder.clone(), row.mode, model, effort).keeping(
                crate::threads::notice::held_anima(&row.folder, daemon)
                    .map(|anima| KeptFolder::new(anima, row.id)),
            );
            codex.change_speed(row.speed.clone());
            codex
        })
    }

    /// The Codex calls of a thread that continues the session of its row (TH209), as
    /// [`Self::for_row`]; none for a different program.
    ///
    /// # Errors
    /// [`ResumeRefused`] when the row names a session, its folder holds the folder of the daemon
    /// and its mode runs in the sandbox of the folder (THR-041).
    pub(in crate::threads::runner) fn continuing(
        row: &ThreadRow,
        daemon: &std::path::Path,
    ) -> Result<Option<Self>, ResumeRefused> {
        Self::for_row(row, None, daemon)
            .map(|codex| codex.resuming(row.session.clone()))
            .transpose()
    }
}
