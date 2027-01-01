//! What a drive job does next. Pure: the record says where it was, and `Seen` what is true now.
//! The state of the filesystem always wins over the record.
#[cfg(test)]
mod tests;

use super::{
    new_drive::State,
    record::{Kind, Phase},
    reports::{Balance, Replace},
};

/// The new drive as the filesystem sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joined {
    No,
    /// A replace is filling it.
    Filling,
    Member,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub target: State,
    pub joined: Joined,
    /// How many members the filesystem expects, without the target of a replace.
    pub members: usize,
    /// How many of those are here and in use.
    pub working: usize,
    pub balance: Balance,
    pub replace: Replace,
    pub mirrored: bool,
    /// The loader did not say from which drive this start came.
    pub no_loader_word: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Mark,
    Erase,
    Join,
    AwaitReplace,
    /// Give up a replace that the kernel cannot go on with, so that it can start again.
    CancelReplace,
    Balance,
    AwaitBalance,
    ResumeBalance,
    Scrub,
    CopyBoot,
    Finish,
    Fail(Problem),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The next start would stop with two drives.
    NoLoaderWord,
    /// The new drive is not connected, before it held anything.
    TargetAbsent,
    /// The new drive holds something that the job did not put there.
    TargetChanged,
    /// The new drive stopped working after it joined.
    TargetLost,
    /// The drive that held the files stopped working. The new drive goes on alone.
    SourceLost,
    /// The same before every file had two copies. The new drive does not have them all.
    SourceNeeded,
    /// A check needs both drives.
    MemberLost,
}

pub fn next(kind: Kind, phase: Phase, seen: &Seen) -> Step {
    if kind == Kind::Check {
        return if seen.members == 2 && seen.working == 2 {
            Step::Scrub
        } else {
            Step::Fail(Problem::MemberLost)
        };
    }
    match seen.joined {
        Joined::Member => after(phase, seen),
        Joined::Filling if seen.replace == Replace::Suspended => Step::CancelReplace,
        Joined::Filling => Step::AwaitReplace,
        Joined::No => before(kind, phase, seen),
    }
}

/// The new drive is not a member. Nothing on it is needed yet.
fn before(kind: Kind, phase: Phase, seen: &Seen) -> Step {
    let joined_once = phase > Phase::Joining || (kind == Kind::Protect && seen.members > 1);
    if joined_once {
        return Step::Fail(Problem::TargetLost);
    }
    if kind == Kind::Protect && seen.no_loader_word {
        return Step::Fail(Problem::NoLoaderWord);
    }
    // The target of a replace was away at the mount.
    if seen.replace == Replace::Suspended {
        return Step::CancelReplace;
    }
    match (phase, seen.target) {
        (_, State::Absent) => Step::Fail(Problem::TargetAbsent),
        (_, State::Foreign) => Step::Fail(Problem::TargetChanged),
        (Phase::Marking, _) => Step::Mark,
        (Phase::Erasing, _) => Step::Erase,
        (_, State::Ours) => Step::Join,
        (_, State::Before) => Step::Fail(Problem::TargetChanged),
    }
}

/// The new drive is a member and works.
fn after(phase: Phase, seen: &Seen) -> Step {
    if seen.working < 2 || seen.members != 2 {
        return Step::Fail(if seen.mirrored {
            Problem::SourceLost
        } else {
            Problem::SourceNeeded
        });
    }
    match seen.balance {
        Balance::Running(_) => return Step::AwaitBalance,
        Balance::Paused => return Step::ResumeBalance,
        Balance::None => {}
    }
    if phase <= Phase::Balancing || !seen.mirrored {
        return Step::Balance;
    }
    match phase {
        Phase::CopyingBoot => Step::CopyBoot,
        Phase::Finishing | Phase::Done => Step::Finish,
        _ => Step::Scrub,
    }
}
