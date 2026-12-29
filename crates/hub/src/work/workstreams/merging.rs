//! Whether the hub merges the pull request of a piece with no person (WKS-034 to WKS-038, WKS-040).
//! Pure. Each fact comes from GitHub or from the record of the hub, never from the report of an
//! agent. A fact that is not known never merges.

use super::{
    Level,
    model::{Course, Standing},
};
use crate::ids::RepositoryId;

/// The permission of the person: the hub may merge into `branch` of `repository` (WKS-034).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permission {
    pub repository: RepositoryId,
    pub branch: String,
    /// The project has a merge procedure of its own: the hub never merges there (WKS-037).
    pub own_procedure: bool,
}

/// What the hub read of one pull request, and of the branch that it goes to.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one independent fact that the hub reads"
)]
pub struct Candidate {
    pub repository: RepositoryId,
    pub branch: String,
    /// The head commit that GitHub shows now.
    pub head: String,
    /// The word of the person on the piece of this workstream that the pull request belongs to;
    /// `None` when it belongs to none.
    pub piece: Option<Standing>,
    pub from_fork: bool,
    pub github: Github,
    pub checks: Checks,
    /// The finish line of the piece on a clean copy, for a repository with no checks (GOA-028).
    pub finish_line: Option<Examined>,
    pub review: Review,
    pub changes_own_checks: bool,
    /// The person permitted a change of the files that define the checks (WKS-040).
    pub own_checks_permitted: bool,
    /// The checks of the branch failed after a merge of the workstream, and no repair passed yet
    /// (WKS-038).
    pub branch_broken: bool,
    /// This pull request repairs the branch, or takes the change back.
    pub repairs_branch: bool,
}

/// What GitHub says of the pull request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Github {
    Ready,
    /// The branch moved and the project asks for a new test.
    Behind,
    Conflict,
    Draft,
    /// A rule of the repository stops it, for example a review by a person.
    Blocked,
    /// GitHub did not work it out yet.
    Unknown,
    Merged,
    Closed,
}

/// The checks of the commit `head`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checks {
    pub head: String,
    /// The checks that the branch requires. One that did not report is `unfinished`.
    pub required: Tally,
    /// Each check that ran, the required ones included.
    pub all: Tally,
    /// The hub read each check of the commit, and not only the first page.
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub passed: u32,
    pub failed: u32,
    pub unfinished: u32,
}

/// One result for one commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Examined {
    pub head: String,
    pub passed: bool,
}

/// The review of the second agent (THR-328).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Review {
    /// The person turned it off.
    Off,
    Unfinished,
    Ended(Examined),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Merge exactly this commit: the caller gives it to GitHub (WKS-036).
    Merge {
        head: String,
    },
    AlreadyMerged,
    /// Nothing to do but wait for a fact.
    Wait(Pending),
    /// The agent of the piece corrects it.
    Correct(Fault),
    /// The hub updates the pull request with its branch, and the checks run again.
    Update,
    /// Only the person can continue.
    Person(Stop),
    /// Never by this workstream.
    Refused(Refusal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    Checks,
    Review,
    Github,
    /// The branch is broken, and this pull request does not repair it.
    Repair,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Checks,
    Review,
    Conflict,
    Draft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The level of the workstream leaves the merge to the person.
    Level,
    OwnChecks,
    /// A rule of the repository needs a person.
    Repository,
    /// The commit has no check and no finish line that ran.
    NothingChecked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The workstream is paused or finished (WKS-001).
    NotActive,
    NotOfThisWorkstream,
    /// The piece is proposed, dropped or finished by the person.
    NotAccepted,
    NoPermission,
    /// The project merges by its own procedure (WKS-037).
    OwnProcedure,
    Fork,
    Closed,
}

/// What the hub does now with `candidate`, in a workstream that is in `course` at `level`, with
/// `permissions`.
#[must_use]
pub fn verdict(
    candidate: &Candidate,
    (course, level): (Course, Level),
    permissions: &[Permission],
) -> Verdict {
    if let Some(refusal) = refusal(candidate, course, permissions) {
        return Verdict::Refused(refusal);
    }
    if candidate.github == Github::Merged {
        return Verdict::AlreadyMerged;
    }
    github(candidate.github)
        .or_else(|| checks(candidate))
        .or_else(|| review(candidate))
        .or_else(|| person(candidate, level))
        .unwrap_or_else(|| Verdict::Merge {
            head: candidate.head.clone(),
        })
}

fn refusal(candidate: &Candidate, course: Course, permissions: &[Permission]) -> Option<Refusal> {
    let permission = permissions.iter().find(|permission| {
        permission.repository == candidate.repository && permission.branch == candidate.branch
    });
    if course != Course::Active {
        return Some(Refusal::NotActive);
    }
    match candidate.piece {
        None => return Some(Refusal::NotOfThisWorkstream),
        Some(Standing::Accepted) => {}
        Some(Standing::Proposed | Standing::Dropped | Standing::Done) => {
            return Some(Refusal::NotAccepted);
        }
    }
    match permission {
        None => Some(Refusal::NoPermission),
        Some(permission) if permission.own_procedure => Some(Refusal::OwnProcedure),
        Some(_) if candidate.from_fork => Some(Refusal::Fork),
        Some(_) => (candidate.github == Github::Closed).then_some(Refusal::Closed),
    }
}

const fn github(state: Github) -> Option<Verdict> {
    match state {
        Github::Conflict => Some(Verdict::Correct(Fault::Conflict)),
        Github::Draft => Some(Verdict::Correct(Fault::Draft)),
        Github::Behind => Some(Verdict::Update),
        Github::Unknown => Some(Verdict::Wait(Pending::Github)),
        // A required check that failed also blocks: `checks` says so before `person` does.
        Github::Ready | Github::Blocked | Github::Merged | Github::Closed => None,
    }
}

/// With required checks, those decide. With none, each check that ran does. With no check at all,
/// the finish line of the piece does.
fn checks(candidate: &Candidate) -> Option<Verdict> {
    let checks = &candidate.checks;
    if checks.head != candidate.head || !checks.complete {
        return Some(Verdict::Wait(Pending::Checks));
    }
    let deciding = if checks.required == Tally::default() {
        checks.all
    } else {
        checks.required
    };
    if deciding.failed > 0 {
        return Some(Verdict::Correct(Fault::Checks));
    }
    if deciding.unfinished > 0 {
        return Some(Verdict::Wait(Pending::Checks));
    }
    if deciding.passed > 0 {
        return None;
    }
    match &candidate.finish_line {
        Some(line) if line.head != candidate.head => Some(Verdict::Wait(Pending::Checks)),
        Some(line) if line.passed => None,
        Some(_) => Some(Verdict::Correct(Fault::Checks)),
        None => Some(Verdict::Person(Stop::NothingChecked)),
    }
}

fn review(candidate: &Candidate) -> Option<Verdict> {
    match &candidate.review {
        Review::Off => None,
        Review::Ended(examined) if examined.head == candidate.head => {
            (!examined.passed).then_some(Verdict::Correct(Fault::Review))
        }
        Review::Ended(_) | Review::Unfinished => Some(Verdict::Wait(Pending::Review)),
    }
}

fn person(candidate: &Candidate, level: Level) -> Option<Verdict> {
    if candidate.changes_own_checks && !candidate.own_checks_permitted {
        Some(Verdict::Person(Stop::OwnChecks))
    } else if candidate.github == Github::Blocked {
        Some(Verdict::Person(Stop::Repository))
    } else if !level.hub_merges() {
        Some(Verdict::Person(Stop::Level))
    } else if candidate.branch_broken && !candidate.repairs_branch {
        Some(Verdict::Wait(Pending::Repair))
    } else {
        None
    }
}
