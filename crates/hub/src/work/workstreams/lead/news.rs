//! What the lead of a workstream has to know (WKS-044, WKS-045). Pure. A fact is fixed words and IDs,
//! never a text, so the hub can store it and tell it in a prompt.

use std::collections::{BTreeMap, HashMap};

use ring::digest::{SHA256, digest};
use uuid::Uuid;

use crate::{
    engine::sealing_keys::hex,
    fleet::agent_threads::Activity,
    work::workstreams::{
        facts,
        model::{Brief, Piece, Seen, Standing, Workstream},
        pieces::{self, Note, State, Wait},
        store::PieceStart,
    },
};

/// The most messages of the person in one prompt. The others are in the next run.
pub const MESSAGES_MAX: usize = 4;

/// The facts that are true now, each with the sentence for the lead.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct News(BTreeMap<String, Fact>);

#[derive(Debug, PartialEq, Eq)]
struct Fact {
    says: String,
    /// It starts a run by itself. Any fact lets the schedule start one (WKS-047).
    wakes: bool,
}

impl News {
    /// The facts of `workstream`, with what its threads do and the `messages` that no run has got.
    #[must_use]
    pub(in crate::work::workstreams) fn of(
        workstream: &Workstream,
        activity: &HashMap<Uuid, Activity>,
        (messages, starts): (&[Uuid], &[PieceStart]),
    ) -> Self {
        let mut news = Self::default();
        let mark = mark(&workstream.definition.brief);
        news.wake(format!("brief:{mark}"), "The brief is new or changed.");
        for piece in &workstream.pieces {
            news.piece(workstream, piece, activity);
        }
        for decision in &workstream.decisions {
            if decision.answer.is_some() {
                let word = format!("answer:{}:{}", decision.id, decision.revision);
                let says = format!("The person answered the question {}.", decision.id);
                news.wake(word, says);
            }
        }
        for message in messages.iter().take(MESSAGES_MAX) {
            news.wake(format!("message:{message}"), "The person wrote to you.");
        }
        for start in starts.iter().filter(|start| start.failed) {
            let says = format!("No agent started on the piece {}.", start.piece);
            news.wake(format!("start:{}:failed", start.launch), says);
        }
        news
    }

    fn piece(
        &mut self,
        workstream: &Workstream,
        piece: &Piece,
        activity: &HashMap<Uuid, Activity>,
    ) {
        let id = piece.id;
        let standing = match piece.standing {
            // The lead made it, and the person has not decided.
            Standing::Proposed => None,
            Standing::Accepted => Some("accepted"),
            Standing::Dropped => Some("dropped"),
            Standing::Done => Some("finished"),
        };
        if let Some(did) = standing {
            let says = format!("The person {did} the piece {id}.");
            self.wake(format!("piece:{id}:{did}"), says);
        }
        if let Some(linked) = piece.pull_request.as_ref() {
            let pull = format!("piece:{id}:pull:{}", linked.number);
            let says = format!("The piece {id} has the pull request {}.", linked.number);
            self.wake(format!("{pull}:linked"), says);
            // While its checks run it says nothing, so a new check alone wakes nobody.
            if let Some((word, is)) = linked.seen.as_ref().and_then(pull_words) {
                let says = format!("The pull request of the piece {id} {is}.");
                self.wake(format!("{pull}:{word}"), says);
            }
        }
        let level = workstream.definition.level;
        let read = facts::of(piece, activity);
        match pieces::state(&read, level) {
            State::Working => {
                let fact = Fact {
                    says: format!("The piece {id} works."),
                    wakes: false,
                };
                self.0.insert(format!("piece:{id}:works"), fact);
            }
            State::WaitsForYou(Wait::Question) => {
                let says = format!("The agent of the piece {id} asks the person.");
                self.wake(format!("piece:{id}:asks"), says);
            }
            _ => {}
        }
        if pieces::note(&read, level) == Some(Note::NothingToShow) {
            let says = format!("The agent of the piece {id} stopped with nothing to show.");
            self.wake(format!("piece:{id}:stopped"), says);
        }
    }

    fn wake(&mut self, word: String, says: impl Into<String>) {
        let says = says.into();
        self.0.insert(word, Fact { says, wakes: true });
    }

    /// Whether one of the facts that `known` does not have wakes the lead.
    #[must_use]
    pub fn wakes(&self, known: &[String]) -> bool {
        self.new_to(known).any(|(_, fact)| fact.wakes)
    }

    /// Whether `known` does not have one of the facts.
    #[must_use]
    pub fn is_new_to(&self, known: &[String]) -> bool {
        self.new_to(known).next().is_some()
    }

    fn new_to<'a>(&'a self, known: &'a [String]) -> impl Iterator<Item = (&'a String, &'a Fact)> {
        (self.0.iter()).filter(|(word, _)| !known.contains(word))
    }

    /// The sentences of the facts that `known` does not have, at most `most`.
    #[must_use]
    pub fn sentences<'a>(&'a self, known: &'a [String], most: usize) -> Vec<&'a str> {
        let new = self.new_to(known).map(|(_, fact)| fact.says.as_str());
        new.take(most).collect()
    }

    /// What stays of `known`: a fact that stopped to be true is new when it comes back.
    #[must_use]
    pub fn still(&self, known: &[String]) -> Vec<String> {
        let mut still = known.to_vec();
        still.retain(|word| self.0.contains_key(word));
        still
    }

    #[must_use]
    pub fn words(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }
}

const fn pull_words(seen: &Seen) -> Option<(&'static str, &'static str)> {
    Some(match seen {
        Seen::Open { ready: false } => return None,
        Seen::Open { ready: true } => ("ready", "is open and its checks passed"),
        Seen::Failed => ("failed", "is open and one of its checks failed"),
        Seen::Closed => ("closed", "is closed with no merge"),
        Seen::Merged(_) => ("merged", "is merged"),
    })
}

/// A short mark of the text of the brief: a different text has a different mark.
fn mark(brief: &Brief) -> String {
    let parts = [
        &brief.purpose,
        &brief.not_part_of_it,
        &brief.finished_when,
        &brief.open_questions,
    ];
    let text = parts.map(|part| format!("{}:{part}", part.len())).concat();
    hex(&digest(&SHA256, text.as_bytes()).as_ref()[..8])
}
