//! The checks of each value after a frame is parsed (K12 Sections 5 and 4.3): counts, ranges and
//! the form of the addresses and branches that a run gets.

use super::{
    FromHub, FromRunner, RunKind,
    from_hub::{Start, Workspace},
    from_runner::{Events, Ready},
};

/// The most programs in a catalogue or an install list.
const PROGRAMS: usize = 16;
/// The most slots of a runner (K12 Section 9).
pub const SLOTS: u32 = 64;
/// The most entries in one `events`, and the largest entry (K8 Section 4.2).
const ENTRIES: usize = 12;
const ENTRY_LARGEST: usize = 32 * 1024;
/// The longest run that a `start` may ask: one day. The hub's default is 4 hours.
const LONGEST_RUN: u32 = 24 * 60 * 60;
/// The largest revision of a copy: the column is a `bigint`.
const LARGEST_COPY: u64 = u64::MAX >> 1;

pub fn from_hub(message: &FromHub) -> bool {
    match message {
        FromHub::Start(start) => start_holds(start),
        FromHub::ForgetSignIn(forget) => copy_holds(forget.copy),
        _ => true,
    }
}

pub fn from_runner(message: &FromRunner) -> bool {
    match message {
        FromRunner::Ready(ready) => ready_holds(ready),
        FromRunner::Events(events) => events_hold(events),
        FromRunner::Refresh(refresh) => copy_holds(refresh.copy),
        _ => true,
    }
}

const fn copy_holds(copy: u64) -> bool {
    copy >= 1 && copy <= LARGEST_COPY
}

fn start_holds(start: &Start) -> bool {
    let parent_holds = (start.kind == RunKind::Worker) == start.parent.is_some();
    parent_holds
        && copy_holds(start.sign_in.copy)
        && (1..=LONGEST_RUN).contains(&start.limits.seconds)
        && start.workspace.as_ref().is_none_or(workspace_holds)
}

fn workspace_holds(workspace: &Workspace) -> bool {
    let address = &workspace.repository;
    address.len() <= 2048
        && address
            .strip_prefix("https://")
            .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_graphic()))
        && !address.contains('@')
        && branch_holds(&workspace.base)
        && branch_holds(&workspace.branch)
}

/// A branch name that git accepts and that can never be read as an option or leave the folder of
/// the refs: no `..`, no leading `-` or `/`, plain ASCII.
fn branch_holds(branch: &str) -> bool {
    (1..=255).contains(&branch.len())
        && !branch.starts_with(['-', '/'])
        && !branch.ends_with(['/', '.'])
        && !branch.contains("..")
        && !branch.contains("//")
        && !std::path::Path::new(branch)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("lock"))
        && branch
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-/+".contains(&b))
}

fn ready_holds(ready: &Ready) -> bool {
    let mut runs: Vec<_> = ready.runs.iter().map(|run| run.run).collect();
    runs.sort_unstable();
    runs.dedup();
    ready.catalogue.len() <= PROGRAMS
        && ready.installed.len() <= PROGRAMS
        && ready.slots <= SLOTS
        && ready.runs.len() <= SLOTS as usize
        && runs.len() == ready.runs.len()
        && ready.limits.as_ref().is_none_or(super::Limits::plausible)
}

fn events_hold(events: &Events) -> bool {
    events.sequence >= 1
        && (1..=ENTRIES).contains(&events.entries.len())
        && events
            .entries
            .iter()
            .all(|entry| serde_json::to_vec(entry).is_ok_and(|bytes| bytes.len() <= ENTRY_LARGEST))
}

#[cfg(test)]
mod tests {
    use super::branch_holds;

    #[test]
    fn k12_5_4_a_branch_is_a_plain_git_name() {
        for good in ["main", "bot/triage/1d8e", "release-1.2", "a+b"] {
            assert!(branch_holds(good), "{good}");
        }
        for bad in [
            "", "-x", "/x", "x/", "a..b", "a//b", "x.lock", "x.", "a b", "a~1", "a:b", "a\\b",
        ] {
            assert!(!branch_holds(bad), "{bad}");
        }
    }
}
