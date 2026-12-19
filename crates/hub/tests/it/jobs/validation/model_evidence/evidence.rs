//! A MODEL, not production code: the evidence rule that H181 proposes for the model reads of the Hub (Section 5
//! of `docs/research/hosting/h181-model-evidence.md`). Each function answers `Known` only from evidence that the
//! rule accepts, and `Unknown` with the gap otherwise. The tests of the sibling modules feed it facts that they read
//! from the real Hub tables and answers, and from the model report that they sent.
//!
//! Assumptions of the model:
//! - The server state of a model report is a fact of the report. The Hub drops it today
//!   (`daemon_core::wire::ServerLoads`), so the tests give it from the body that they sent.
//! - An answer of a server is a `model_measure` that ended succeeded for the copy (`compute.validations`). A record of
//!   use (`reportModelUse`) would count too; the tests do not send one.
//! - The window is the 60 seconds of `MAX_REPORT_AGE` of the model-address route.
//! - No K11 report reads the keep file of a node, so a persisted policy is never known.
//!
//! Delete this file with its module, when the tests of T1, T2, T4 and T5 of the record land.

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Evidence<T> {
    Known(T),
    Unknown(Gap),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gap {
    /// The last report lists the copy on no server, or not ready.
    NotLoaded,
    /// The last report is older than the window.
    Stale,
    /// The same report says that the server of the copy is not ready.
    ServerNotReady,
    /// A port listens and the router lists the copy, but no answer of that server is in the window.
    ListenerOnly,
    /// The last keep job of the copy did not end done.
    KeepNotDone,
    /// The report was made before the last keep job ended.
    ReportBeforeKeep,
    /// No authenticated report reads the keep file of the node.
    NoDiskReading,
    /// The copy is a found copy: it took no variant of the library.
    FoundCopy,
    /// The variant that the copy took is not the variant of the library now.
    VariantReplaced,
}

/// One copy in one model report.
pub(super) struct Report<'a> {
    pub ended_at: DateTime<Utc>,
    pub server: Uuid,
    pub server_state: &'a str,
    pub load: Option<&'a str>,
}

/// The last answer that a server gave for the copy.
pub(super) struct Answer {
    pub server: Uuid,
    pub ended_at: DateTime<Utc>,
}

/// When a server of the machine last served the copy, if the evidence holds.
pub(super) fn served(
    report: &Report<'_>,
    answer: Option<&Answer>,
    now: DateTime<Utc>,
    window: TimeDelta,
) -> Evidence<DateTime<Utc>> {
    if !matches!(report.load, Some("ready" | "active")) {
        return Evidence::Unknown(Gap::NotLoaded);
    }
    if now - report.ended_at > window {
        return Evidence::Unknown(Gap::Stale);
    }
    if report.server_state != "ready" {
        return Evidence::Unknown(Gap::ServerNotReady);
    }
    match answer {
        Some(answer) if answer.server == report.server && now - answer.ended_at <= window => {
            Evidence::Known(answer.ended_at)
        }
        _ => Evidence::Unknown(Gap::ListenerOnly),
    }
}

/// The pin and the idle time of the load of the last report.
pub(super) struct Held {
    pub pinned: bool,
    pub idle_seconds: u32,
    pub read_at: DateTime<Utc>,
}

/// The last `model_keep` job of the copy.
pub(super) struct KeepJob<'a> {
    pub state: &'a str,
    pub ended_at: Option<DateTime<Utc>>,
}

/// The policy that the node holds in memory for the copy, if the evidence holds.
pub(super) fn held_policy(
    load: Option<&Held>,
    last_keep: Option<&KeepJob<'_>>,
) -> Evidence<(bool, u32)> {
    let Some(load) = load else {
        return Evidence::Unknown(Gap::NotLoaded);
    };
    if let Some(job) = last_keep {
        if job.state != "DONE" {
            return Evidence::Unknown(Gap::KeepNotDone);
        }
        if job.ended_at.is_none_or(|ended| ended > load.read_at) {
            return Evidence::Unknown(Gap::ReportBeforeKeep);
        }
    }
    Evidence::Known((load.pinned, load.idle_seconds))
}

/// The policy in the keep file of the node: K11 gives no report of it.
pub(super) fn persisted_policy() -> Evidence<(bool, u32)> {
    Evidence::Unknown(Gap::NoDiskReading)
}

/// The variant of the library that the copy is a copy of, if it is still that variant.
pub(super) fn variant_of(copy: Option<Uuid>, library: Option<Uuid>) -> Evidence<Uuid> {
    match (copy, library) {
        (None, _) => Evidence::Unknown(Gap::FoundCopy),
        (Some(took), Some(now)) if took == now => Evidence::Known(took),
        (Some(_), _) => Evidence::Unknown(Gap::VariantReplaced),
    }
}

/// The cases of the model that no Hub fixture of the sibling modules gives.
#[test]
fn h181_the_model_gives_unknown_for_an_old_report_a_copy_not_loaded_and_a_found_copy() {
    let now = crate::hub::start();
    let window = TimeDelta::seconds(60);
    let server = Uuid::now_v7();
    let answer = Answer {
        server,
        ended_at: now,
    };
    let report = |ended_at, load| Report {
        ended_at,
        server,
        server_state: "ready",
        load,
    };
    let old = now - TimeDelta::seconds(61);
    assert_eq!(
        served(&report(old, Some("ready")), Some(&answer), now, window),
        Evidence::Unknown(Gap::Stale)
    );
    assert_eq!(
        served(&report(now, Some("loading")), Some(&answer), now, window),
        Evidence::Unknown(Gap::NotLoaded)
    );
    assert_eq!(
        served(&report(now, Some("ready")), Some(&answer), now, window),
        Evidence::Known(now)
    );
    assert_eq!(held_policy(None, None), Evidence::Unknown(Gap::NotLoaded));
    assert_eq!(
        variant_of(None, Some(server)),
        Evidence::Unknown(Gap::FoundCopy)
    );
}
