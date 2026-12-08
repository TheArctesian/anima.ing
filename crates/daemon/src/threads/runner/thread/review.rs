//! Person-authored comments on accepted local checkpoint diffs.

use std::fmt::Write as _;

use agent_threads::control::Refusal;
use agent_threads::git::Changes;
use agent_threads::git::workspace::{Comment, NewComment, ReviewSend, RoundState, ViewScope};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use super::{Step, Thread};

mod anchor;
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
    ) -> Result<Option<bool>, Refusal> {
        self.rounds
            .iter()
            .find(|round| round.id == send.id)
            .map(|round| intent_of(send).map(|intent| round.intent == intent))
            .transpose()
    }

    pub(in crate::threads::runner) fn contains(&self, id: Uuid) -> bool {
        self.notes.iter().any(|note| note.id == id)
    }

    pub(in crate::threads::runner) fn add(
        &mut self,
        add: NewComment,
        digest: [u8; 32],
    ) -> Result<(), Refusal> {
        if self.contains(add.id) {
            return Ok(());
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
            path: add.path,
            anchor,
            body: add.text,
            round: None,
            handled: false,
        });
        Ok(())
    }

    pub(in crate::threads::runner) fn remove_draft(&mut self, id: Uuid) -> Result<(), Refusal> {
        let index = self
            .notes
            .iter()
            .position(|note| note.id == id && note.round.is_none())
            .ok_or(Refusal::RequestGone)?;
        self.notes.remove(index);
        Ok(())
    }

    pub(in crate::threads::runner) fn set_handled(
        &mut self,
        id: Uuid,
        handled: bool,
    ) -> Result<(), Refusal> {
        let note = self
            .notes
            .iter_mut()
            .find(|note| note.id == id && note.round.is_some())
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
            })
            .sum::<usize>()
            + 280 * self.rounds.len()
    }

    pub(in crate::threads::runner) fn shown(
        &self,
        scope: ViewScope,
        changes: &Changes,
    ) -> Vec<Comment> {
        if changes.truncated {
            return Vec::new();
        }
        self.notes
            .iter()
            .filter(|note| note.scope == scope)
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

    pub(in crate::threads::runner) fn settled(&mut self, id: Uuid, state: RoundState) {
        if let Some(round) = self.rounds.iter_mut().find(|round| round.id == id)
            && !matches!(round.state, RoundState::Received | RoundState::Cancelled)
        {
            round.state = state;
        }
    }

    fn compose(&self, send: &ReviewSend) -> Result<String, Refusal> {
        let drafts = self
            .notes
            .iter()
            .filter(|note| note.scope == send.scope && note.round.is_none());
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
        text.push_str("Review comments\n");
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

    fn queued(&mut self, send: &ReviewSend, intent: [u8; 32]) {
        self.rounds.push(Round {
            id: send.id,
            scope: send.scope,
            state: RoundState::Queued,
            intent,
        });
        for note in &mut self.notes {
            if note.scope == send.scope && note.round.is_none() {
                note.round = Some(send.id);
            }
        }
    }
}

impl Thread {
    pub(in crate::threads::runner) fn queue_review(
        &mut self,
        send: &ReviewSend,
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
        let text = self.review.compose(send)?;
        let steps = self.queue(send.id, text)?;
        self.review.queued(send, intent);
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
