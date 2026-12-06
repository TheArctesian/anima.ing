//! Person-authored comments on accepted local checkpoint diffs.

use std::fmt::Write as _;

use agent_threads::control::Refusal;
use agent_threads::git::workspace::{NewComment, ReviewSend, RoundState, ViewScope};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use super::super::git::RepositoryReview;
use super::{Step, Thread};

mod anchor;
mod presentation;
use anchor::Anchor;

const MOST_COMMENTS: usize = 24;
const MOST_BODY_BYTES: usize = 1_024;
const MOST_SUMMARY_BYTES: usize = 2_048;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::threads::runner) struct Review {
    notes: Vec<Note>,
    rounds: Vec<Round>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Note {
    id: Uuid,
    scope: ViewScope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    repository: Option<RepositoryReview>,
    path: String,
    anchor: Anchor,
    body: String,
    round: Option<Uuid>,
    handled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Round {
    id: Uuid,
    scope: ViewScope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    repository: Option<RepositoryReview>,
    state: RoundState,
    #[serde(default)]
    intent: [u8; 32],
}

impl Review {
    pub(in crate::threads::runner) fn is_empty(&self) -> bool {
        self.notes.is_empty() && self.rounds.is_empty()
    }

    pub(in crate::threads::runner) fn is_round(&self, id: Uuid) -> bool {
        self.rounds.iter().any(|round| round.id == id)
    }

    pub(in crate::threads::runner) fn replayed(
        &self,
        send: &ReviewSend,
        repository: Option<&RepositoryReview>,
    ) -> Result<Option<bool>, Refusal> {
        self.rounds
            .iter()
            .find(|round| round.id == send.id)
            .map(|round| {
                intent_of(send)
                    .map(|intent| round.repository.as_ref() == repository && round.intent == intent)
            })
            .transpose()
    }

    pub(in crate::threads::runner) fn add(
        &mut self,
        add: NewComment,
        digest: [u8; 32],
        repository: Option<&RepositoryReview>,
    ) -> Result<(), Refusal> {
        if let Some(previous) = self.notes.iter().find(|note| note.id == add.id) {
            return if previous.repository.as_ref() == repository {
                Ok(())
            } else {
                Err(Refusal::BadValue)
            };
        }
        if self.notes.len() >= MOST_COMMENTS
            || add.text.trim().is_empty()
            || add.text.len() > MOST_BODY_BYTES
        {
            return Err(Refusal::BadValue);
        }
        let anchor = Anchor::at(&add.patch, digest, add.side, add.line)
            .ok_or_else(|| refuse("Choose a line of the complete patch."))?;
        self.notes.push(Note {
            id: add.id,
            scope: add.scope,
            repository: repository.cloned(),
            path: add.path,
            anchor,
            body: add.text,
            round: None,
            handled: false,
        });
        Ok(())
    }

    pub(in crate::threads::runner) fn remove_draft(
        &mut self,
        id: Uuid,
        repository: Option<&RepositoryReview>,
    ) -> Result<(), Refusal> {
        let index = self
            .notes
            .iter()
            .position(|note| {
                note.id == id && note.repository.as_ref() == repository && note.round.is_none()
            })
            .ok_or(Refusal::RequestGone)?;
        self.notes.remove(index);
        Ok(())
    }

    pub(in crate::threads::runner) fn set_handled(
        &mut self,
        id: Uuid,
        handled: bool,
        repository: Option<&RepositoryReview>,
    ) -> Result<(), Refusal> {
        let note = self
            .notes
            .iter_mut()
            .find(|note| {
                note.id == id && note.repository.as_ref() == repository && note.round.is_some()
            })
            .ok_or(Refusal::RequestGone)?;
        note.handled = handled;
        Ok(())
    }

    pub(in crate::threads::runner) fn cost(&self) -> usize {
        self.notes
            .iter()
            .map(|note| {
                let excerpt = note.anchor.excerpt.iter().map(String::len).sum::<usize>();
                400 + 6 * (note.path.len() + note.body.len() + excerpt)
                    + note
                        .repository
                        .as_ref()
                        .map_or(0, RepositoryReview::record_cost)
            })
            .sum::<usize>()
            + self
                .rounds
                .iter()
                .map(|round| {
                    280 + round
                        .repository
                        .as_ref()
                        .map_or(0, RepositoryReview::record_cost)
                })
                .sum::<usize>()
    }

    pub(in crate::threads::runner) fn settled(&mut self, id: Uuid, state: RoundState) {
        if let Some(round) = self.rounds.iter_mut().find(|round| round.id == id)
            && !matches!(round.state, RoundState::Received | RoundState::Cancelled)
        {
            round.state = state;
        }
    }

    fn compose(
        &self,
        send: &ReviewSend,
        repository: Option<&RepositoryReview>,
    ) -> Result<String, Refusal> {
        let drafts = self.notes.iter().filter(|note| {
            note.scope == send.scope
                && note.repository.as_ref() == repository
                && note.round.is_none()
        });
        if self.rounds.len() >= MOST_COMMENTS || send.notes.is_empty() {
            return Err(Refusal::BadValue);
        }
        if drafts
            .clone()
            .map(|note| note.id)
            .ne(send.notes.iter().copied())
        {
            return Err(refuse(
                "Refresh the draft comments before sending this review.",
            ));
        }
        let mut text = send.message.trim().to_owned();
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str("Review comments");
        if let Some(repo) = repository {
            let name = serde_json::to_string(repo.name()).map_err(|_| Refusal::BadValue)?;
            let _ = write!(text, " in repository {name}");
        }
        text.push('\n');
        for note in drafts {
            let path = serde_json::to_string(&note.path).map_err(|_| Refusal::BadValue)?;
            let side = match note.anchor.side {
                agent_threads::git::workspace::Side::Old => "old",
                agent_threads::git::workspace::Side::New => "new",
            };
            let _ = write!(
                text,
                "\nFile {path}, {side} line {} in the captured diff\n\n{}\n\n",
                note.anchor.line, note.body
            );
            for line in &note.anchor.excerpt {
                let _ = writeln!(text, "    {line}");
            }
        }
        Ok(text)
    }

    fn queued(
        &mut self,
        send: &ReviewSend,
        intent: [u8; 32],
        repository: Option<&RepositoryReview>,
    ) {
        self.rounds.push(Round {
            id: send.id,
            scope: send.scope,
            repository: repository.cloned(),
            state: RoundState::Queued,
            intent,
        });
        for note in &mut self.notes {
            if note.scope == send.scope
                && note.repository.as_ref() == repository
                && note.round.is_none()
            {
                note.round = Some(send.id);
            }
        }
    }
}

impl Thread {
    pub(in crate::threads::runner) fn queue_review(
        &mut self,
        send: &ReviewSend,
        repository: Option<&RepositoryReview>,
    ) -> Result<Vec<Step>, Refusal> {
        if self
            .row
            .queued
            .iter()
            .chain(&self.prepared_queue)
            .any(|queued| queued.id == send.id)
        {
            return Err(Refusal::BadValue);
        }
        let intent = intent_of(send)?;
        let text = self.review.compose(send, repository)?;
        let steps = self.queue(send.id, text)?;
        self.review.queued(send, intent, repository);
        Ok(steps)
    }
}

fn intent_of(send: &ReviewSend) -> Result<[u8; 32], Refusal> {
    if send.notes.len() > MOST_COMMENTS || send.message.len() > MOST_SUMMARY_BYTES {
        return Err(Refusal::BadValue);
    }
    let words = serde_json::to_vec(&(send.scope, send.message.trim(), &send.notes))
        .map_err(|_| Refusal::BadValue)?;
    Ok(Sha256::digest(words).into())
}

fn refuse(said: &str) -> Refusal {
    Refusal::CannotChange {
        said: said.to_owned(),
    }
}
