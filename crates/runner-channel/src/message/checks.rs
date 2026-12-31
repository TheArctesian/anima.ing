//! The checks of each value after a frame is parsed (K12 Sections 5 and 4.3): counts, ranges and
//! the form of the addresses and branches that a run gets.

use super::{
    FromHub, FromRunner, RefreshOutcome, RunKind,
    from_hub::{RefreshAck, Start, Workspace},
    from_runner::{Events, Installed, Ready},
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
/// The longest test of an account (THR-347).
const LONGEST_CHECK: u32 = 90;
/// The largest revision of a copy: the column is a `bigint`.
const LARGEST_COPY: u64 = u64::MAX >> 1;

pub fn from_hub(message: &FromHub) -> bool {
    match message {
        FromHub::Start(start) => start_holds(start),
        FromHub::ForgetSignIn(forget) => copy_holds(forget.copy),
        FromHub::RefreshAck(ack) => ack_holds(ack),
        _ => true,
    }
}

pub fn from_runner(message: &FromRunner) -> bool {
    match message {
        FromRunner::Ready(ready) => ready_holds(ready),
        FromRunner::Events(events) => events_hold(events),
        FromRunner::Refresh(refresh) => copy_holds(refresh.copy),
        FromRunner::Installed(installed) => installed_holds(installed),
        FromRunner::LoginStep(step) => super::login::step_holds(step),
        _ => true,
    }
}

/// A `kept` answer names the new revision; the other answers name none.
fn ack_holds(ack: &RefreshAck) -> bool {
    match (ack.outcome, ack.copy) {
        (RefreshOutcome::Kept, Some(copy)) => copy_holds(copy),
        (RefreshOutcome::Kept, None) | (_, Some(_)) => false,
        (_, None) => true,
    }
}

/// The source and the SHA-256 of a script come together, or not at all.
fn installed_holds(installed: &Installed) -> bool {
    match (&installed.source, &installed.sha256) {
        (Some(source), Some(sha256)) => address_holds(source) && sha256_holds(sha256),
        (None, None) => true,
        _ => false,
    }
}

const fn sha256_holds(sha256: &str) -> bool {
    let bytes = sha256.as_bytes();
    if bytes.len() != 64 {
        return false;
    }
    let mut at = 0;
    while at < bytes.len() {
        if !matches!(bytes[at], b'0'..=b'9' | b'a'..=b'f') {
            return false;
        }
        at += 1;
    }
    true
}

/// An `https` address of at most 2,048 characters, plain ASCII, with no `@`: no user name or
/// password can ride in it into a log or an audit entry.
fn address_holds(address: &str) -> bool {
    address.len() <= 2048
        && address
            .strip_prefix("https://")
            .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_graphic()))
        && !address.contains('@')
}

const fn copy_holds(copy: u64) -> bool {
    copy >= 1 && copy <= LARGEST_COPY
}

fn start_holds(start: &Start) -> bool {
    let parent_holds = (start.kind == RunKind::Worker) == start.parent.is_some();
    parent_holds
        && (start.kind != RunKind::Check || check_holds(start))
        && copy_holds(start.sign_in.copy)
        && (1..=LONGEST_RUN).contains(&start.limits.seconds)
        && start.workspace.as_ref().is_none_or(workspace_holds)
        && start
            .workspace
            .as_ref()
            .and_then(|w| w.saved)
            .is_none_or(|key| {
                start.kind == RunKind::Session
                    && start.access.as_str() == "ask"
                    && start.git.is_some()
                    && !key.account.is_nil()
                    && !key.repository.is_nil()
            })
}

/// A test of an account gets no project, no git token and no more than the access `ask`.
fn check_holds(start: &Start) -> bool {
    start.workspace.is_none()
        && start.git.is_none()
        && start.access.as_str() == "ask"
        && start.limits.seconds <= LONGEST_CHECK
}

fn workspace_holds(workspace: &Workspace) -> bool {
    address_holds(&workspace.repository)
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
    use serde_json::{Value, json};

    use super::{
        super::{FromHub, FromRunner, decode_from_hub, decode_from_runner},
        branch_holds,
    };

    const RUN: &str = "0193d1d8-0000-7000-8000-000000000001";
    const SHA: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

    fn bytes(value: &Value) -> Vec<u8> {
        serde_json::to_vec(value).expect("json")
    }

    #[test]
    fn th218_a_kept_refresh_ack_names_the_new_revision_and_no_other_does() {
        let kept = json!({"type": "refreshAck", "run": RUN, "outcome": "kept", "copy": 9});
        let Ok(FromHub::RefreshAck(ack)) = decode_from_hub(&bytes(&kept)) else {
            panic!("a refreshAck");
        };
        assert_eq!(ack.copy, Some(9));
        for bad in [
            json!({"type": "refreshAck", "run": RUN, "outcome": "kept"}),
            json!({"type": "refreshAck", "run": RUN, "outcome": "kept", "copy": 0}),
            json!({"type": "refreshAck", "run": RUN, "outcome": "stale", "copy": 9}),
        ] {
            assert!(decode_from_hub(&bytes(&bad)).is_err(), "{bad}");
        }
        let stale = json!({"type": "refreshAck", "run": RUN, "outcome": "stale"});
        assert!(decode_from_hub(&bytes(&stale)).is_ok());
    }

    fn installed(source: Option<&str>, sha256: Option<&str>) -> Value {
        let mut frame = json!({
            "type": "installed", "request": RUN, "program": "codex", "version": "0.71.0",
            "outcome": "installed"
        });
        if let Some(source) = source {
            frame["source"] = json!(source);
        }
        if let Some(sha256) = sha256 {
            frame["sha256"] = json!(sha256);
        }
        frame
    }

    #[test]
    fn th217_installed_names_the_source_and_the_sha256_together_or_neither() {
        let named = installed(Some("https://vendor.example/install.sh"), Some(SHA));
        let Ok(FromRunner::Installed(frame)) = decode_from_runner(&bytes(&named)) else {
            panic!("an installed");
        };
        assert_eq!(frame.sha256.as_deref(), Some(SHA));
        assert!(decode_from_runner(&bytes(&installed(None, None))).is_ok());
        let upper = SHA.to_uppercase();
        let long = format!("https://vendor.example/{}", "a".repeat(2048));
        for (source, sha256) in [
            (Some("https://vendor.example/install.sh"), None),
            (None, Some(SHA)),
            (Some("http://vendor.example/install.sh"), Some(SHA)),
            (Some("https://user:password@vendor.example/x"), Some(SHA)),
            (Some("https://vendor.example/a b"), Some(SHA)),
            (Some(long.as_str()), Some(SHA)),
            (Some("https://vendor.example/install.sh"), Some(&SHA[1..])),
            (
                Some("https://vendor.example/install.sh"),
                Some(upper.as_str()),
            ),
        ] {
            let frame = installed(source, sha256);
            assert!(decode_from_runner(&bytes(&frame)).is_err(), "{frame}");
        }
    }

    #[test]
    fn th218_a_refresh_marks_the_last_read_and_old_readers_take_it_as_not_last() {
        let refresh = json!({
            "type": "refresh", "run": RUN, "program": "codex", "copy": 3,
            "signIn": "e30=", "last": true
        });
        let Ok(FromRunner::Refresh(parsed)) = decode_from_runner(&bytes(&refresh)) else {
            panic!("a refresh");
        };
        assert!(parsed.last);
        let encoded = FromRunner::Refresh(parsed).encode().expect("encoded");
        assert!(String::from_utf8_lossy(&encoded).contains("\"last\":true"));
        let plain =
            json!({"type": "refresh", "run": RUN, "program": "codex", "copy": 3, "signIn": "e30="});
        let Ok(FromRunner::Refresh(parsed)) = decode_from_runner(&bytes(&plain)) else {
            panic!("a refresh");
        };
        assert!(!parsed.last);
        let encoded = FromRunner::Refresh(parsed).encode().expect("encoded");
        assert!(!String::from_utf8_lossy(&encoded).contains("last"));
    }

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
