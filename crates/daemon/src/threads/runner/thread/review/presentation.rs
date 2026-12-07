//! Render stored review notes against the selected checkpoint patch.

use agent_threads::git::Changes;
use agent_threads::git::workspace::{Comment, ViewScope};
use sha2::{Digest as _, Sha256};

use super::{RepositoryReview, Review};

impl Review {
    pub(in crate::threads::runner) fn shown(
        &self,
        scope: ViewScope,
        repository: Option<&RepositoryReview>,
        changes: &Changes,
    ) -> Vec<Comment> {
        if changes.truncated {
            return Vec::new();
        }
        self.notes
            .iter()
            .filter(|note| note.scope == scope && note.repository.as_ref() == repository)
            .map(|note| {
                let file = changes
                    .files
                    .iter()
                    .find(|file| file.path == note.path && !file.binary);
                let line = file
                    .and_then(|file| file.patch.as_deref())
                    .and_then(|patch| {
                        note.anchor
                            .locate(patch, Sha256::digest(patch.as_bytes()).into())
                    });
                let round = self
                    .rounds
                    .iter()
                    .filter(|round| round.repository.as_ref() == repository)
                    .enumerate()
                    .find(|(_, round)| Some(round.id) == note.round);
                Comment {
                    id: note.id,
                    path: note.path.clone(),
                    side: note.anchor.side,
                    original_line: note.anchor.line,
                    line,
                    text: note.body.clone(),
                    round: round.and_then(|(index, _)| u32::try_from(index + 1).ok()),
                    state: round.map(|(_, round)| round.state),
                    handled: note.handled,
                }
            })
            .collect()
    }
}
