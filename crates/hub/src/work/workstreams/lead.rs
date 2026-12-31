//! The tools of the lead (WKS-014, WKS-015, WKS-017). A run of the lead is bound to one workstream
//! by the hub, so no call names a workstream. [`calls`] reads a call, and [`refusal`] says whether
//! the workstream permits it: the rule is here and not in the prompt. [`runs`] answers a call in one
//! transaction, and [`reading`] is the text that the lead reads. The rest is pure.
//!
//! No tool answers a question, accepts, drops or finishes a piece, or changes the level: these are
//! the word of the person. [`starting`] starts the agent of a piece. No tool merges a piece yet (WK10).

pub mod calls;
mod doing;
mod fitted;
pub mod news;
mod pace;
pub mod pulls;
pub(super) mod reading;
mod room;
pub mod runs;
pub(super) mod starting;
pub mod telling;
pub mod waking;

use self::{
    calls::{Call, Start},
    reading::ended,
};
use super::model::{Course, Piece, Standing, Workstream};
use crate::ids::WorkstreamPieceId;

/// The most pieces that wait for the person to accept them, so a lead that repeats itself cannot
/// fill the workstream.
pub const PROPOSED_MAX: usize = 50;
/// The most open questions.
pub const QUESTIONS_MAX: usize = 20;

/// Why the hub refuses a call that reads well. The words go to the lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("The person finished this workstream. You can only read it.")]
    Finished,
    #[error("This workstream has no piece with that ID. Read the workstream again.")]
    NoPiece,
    #[error("That piece is done or dropped.")]
    PieceEnded,
    #[error("50 pieces wait for the person to accept them. Propose no more now.")]
    ManyProposed,
    #[error("20 questions wait for the person. Ask no more now.")]
    ManyQuestions,
}

/// Why `workstream` does not permit `call`; `None` when it does. Each tool of today only proposes,
/// so each level permits it (WKS-018).
#[must_use]
pub fn refusal(workstream: &Workstream, call: &Call) -> Option<Refused> {
    if matches!(call, Call::Read) {
        return None;
    }
    if workstream.course == Course::Finished {
        return Some(Refused::Finished);
    }
    let known = |id: &WorkstreamPieceId| workstream.piece(*id).is_some();
    if !names(call).iter().all(known) {
        return Some(Refused::NoPiece);
    }
    match call {
        Call::Propose(_) => {
            let proposed = |piece: &&Piece| piece.standing == Standing::Proposed;
            let waiting = workstream.pieces.iter().filter(proposed).count();
            (waiting >= PROPOSED_MAX).then_some(Refused::ManyProposed)
        }
        Call::ProposeDrop { piece, .. } => (workstream.piece(*piece))
            .is_some_and(ended)
            .then_some(Refused::PieceEnded),
        Call::Ask(_) => {
            let open = workstream
                .decisions
                .iter()
                .filter(|one| one.answer.is_none());
            (open.count() >= QUESTIONS_MAX).then_some(Refused::ManyQuestions)
        }
        // `starting` has the rules of a start: they need what the threads do.
        Call::Read | Call::Move { .. } | Call::Summarise { .. } | Call::Start(_) => None,
    }
}

/// The pieces that a call names.
fn names(call: &Call) -> Vec<WorkstreamPieceId> {
    match call {
        Call::Read | Call::Summarise { .. } => Vec::new(),
        Call::Propose(proposal) => proposal.outline.waits_for.clone(),
        Call::Move { piece, after } => std::iter::once(*piece).chain(*after).collect(),
        Call::ProposeDrop { piece, .. } | Call::Start(Start { piece, .. }) => vec![*piece],
        Call::Ask(question) => question.pieces.clone(),
    }
}

/// The order of `pieces` with `piece` directly after `after`, or first (WKS-008).
#[must_use]
pub fn moved(
    pieces: &[WorkstreamPieceId],
    piece: WorkstreamPieceId,
    after: Option<WorkstreamPieceId>,
) -> Vec<WorkstreamPieceId> {
    let mut order: Vec<_> = pieces.iter().copied().filter(|id| *id != piece).collect();
    let place = after.map_or(0, |after| {
        (order.iter().position(|id| *id == after)).map_or(order.len(), |found| found + 1)
    });
    order.insert(place, piece);
    order
}
