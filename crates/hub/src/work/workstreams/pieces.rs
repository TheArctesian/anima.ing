//! The state of a piece of work, from facts (WKS-005 to WKS-008, WKS-031, WKS-040). Pure.

use super::Level;

/// The rounds of corrections after which a review that still blocks waits for the person.
pub const REVIEW_ROUNDS: u32 = 2;
/// The starts with no result after which a piece waits for the person.
pub const EMPTY_STARTS: u32 = 3;

/// What the hub knows of one piece.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one independent fact that the hub reads"
)]
pub struct Facts {
    pub accepted: bool,
    pub dropped: bool,
    /// The person said that the piece is done. Never the word of an agent.
    pub done_by_person: bool,
    /// A goal of the piece is reached with its checks (GOA-012).
    pub goal_reached: bool,
    /// The target branch holds the commits of the piece, in a project with a merge procedure of its
    /// own (WKS-037).
    pub landed: bool,
    pub pull_request: Option<PullRequest>,
    pub threads: Threads,
    /// The last report of an agent says that the piece is done.
    pub says_done: bool,
    pub needs: Option<Need>,
    /// The rounds of corrections that a review still blocks after.
    pub review_rounds: u32,
    /// The starts in a row that ended with nothing to show.
    pub empty_starts: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PullRequest {
    Open {
        /// Each condition of the merge holds, except the word of the person.
        ready: bool,
    },
    /// Merged into a branch that finishes the piece.
    Merged,
    /// Merged into a different branch, which finishes nothing (WKS-034).
    MergedElsewhere,
    /// Closed with no merge.
    Closed,
}

/// The threads of one piece.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Threads {
    /// Threads that were started, also those that ended.
    pub started: u32,
    /// Threads with a turn now.
    pub working: u32,
    /// Threads with a request that only the person answers.
    pub asking: u32,
}

/// Something that only the person can give, or a rule of the brief (WKS-040).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// A sign-in, a secret, a payment or a computer.
    Access,
    /// The brief says that the person decides this subject.
    Decision,
    /// The pull request changes a file that defines its own checks.
    OwnChecks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Proposed,
    Accepted,
    Working,
    InReview,
    WaitsForYou(Wait),
    Done,
    Dropped,
}

/// Why a piece waits for the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    Question,
    Needs(Need),
    ReviewBlocks,
    NoResult,
    Merge,
}

/// One more line of the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// "Says it is done", with the fact that is missing (WKS-007).
    SaysDone(Missing),
    /// "Stopped, nothing to show" (WKS-031).
    NothingToShow,
    /// The person changed a decision that the piece uses (WKS-024).
    DecisionChanged,
    /// The person changed the brief (WKS-032).
    BriefChanged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// The pull request is not merged.
    Merge,
    /// There is no open pull request and no goal that is reached.
    Result,
}

/// The state of a piece in a workstream of `level`.
///
/// The person's word that drops the piece comes first, also after a merge. Then a fact that finishes
/// it, so a merged piece is Done also when a thread of it still works. A piece that waits for the person comes before one that works: the wait is what the
/// person must see.
#[must_use]
pub fn state(facts: &Facts, level: Level) -> State {
    if facts.dropped {
        return State::Dropped;
    }
    if finished(facts) {
        return State::Done;
    }
    if let Some(wait) = wait(facts, level) {
        return State::WaitsForYou(wait);
    }
    if facts.threads.working > 0 {
        return State::Working;
    }
    if matches!(facts.pull_request, Some(PullRequest::Open { .. })) {
        return State::InReview;
    }
    if facts.accepted || facts.threads.started > 0 {
        State::Accepted
    } else {
        State::Proposed
    }
}

/// The note of the row, when the facts and the threads do not agree.
#[must_use]
pub fn note(facts: &Facts, level: Level) -> Option<Note> {
    if matches!(state(facts, level), State::Done | State::Dropped) {
        return None;
    }
    let open = matches!(facts.pull_request, Some(PullRequest::Open { .. }));
    if facts.says_done {
        let missing = if open {
            Missing::Merge
        } else {
            Missing::Result
        };
        return Some(Note::SaysDone(missing));
    }
    let ended = facts.threads.started > 0 && facts.threads.working == 0;
    let asks = facts.threads.asking > 0 || facts.needs.is_some();
    let elsewhere = facts.pull_request == Some(PullRequest::MergedElsewhere);
    (ended && !asks && !open && !elsewhere).then_some(Note::NothingToShow)
}

const fn finished(facts: &Facts) -> bool {
    matches!(facts.pull_request, Some(PullRequest::Merged))
        || facts.goal_reached
        || facts.landed
        || facts.done_by_person
}

fn wait(facts: &Facts, level: Level) -> Option<Wait> {
    if facts.threads.asking > 0 {
        return Some(Wait::Question);
    }
    if let Some(need) = facts.needs {
        return Some(Wait::Needs(need));
    }
    if facts.review_rounds >= REVIEW_ROUNDS {
        return Some(Wait::ReviewBlocks);
    }
    if facts.empty_starts >= EMPTY_STARTS {
        return Some(Wait::NoResult);
    }
    let ready = matches!(facts.pull_request, Some(PullRequest::Open { ready: true }));
    (ready && !level.hub_merges()).then_some(Wait::Merge)
}
