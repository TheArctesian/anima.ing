//! A machine check as K1 serves it. Pure: the hub's clock is a parameter (CQ-021).

#![expect(
    clippy::unused_async_trait_impl,
    reason = "async-graphql Enum and SimpleObject derive async trait implementations"
)]

use async_graphql::{Enum, SimpleObject};
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{BatchMachineCheck, MachineCheck, MachineCheckId, MachineCheckState};

/// Three reads of the daemon, which checks each 10 minutes: an older report says nothing of now.
const OUT_OF_DATE_AFTER: TimeDelta = TimeDelta::minutes(30);

/// The furthest ahead of the hub's clock that the time of a report may be when it comes, as for a
/// point (MET-017). A report from further ahead came from a wrong clock, and its age stays unknown
/// also when the hub's clock reaches its time.
const AHEAD: TimeDelta = TimeDelta::seconds(60);

const HELP: &str = "https://www.anima.ing/support#";

/// A report as the hub keeps it, with the time by the hub's clock at which it first came.
#[derive(Clone, Debug)]
pub struct Received {
    pub report: BatchMachineCheck,
    pub received_at: DateTime<Utc>,
}

/// The newest "Check this machine" of a device.
#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct DeviceMachineCheck {
    /// When the device made the checks, by its clock.
    pub checked_at: DateTime<Utc>,
    /// Whether the report is too old to say how the device is now; then no state is `OK`.
    pub out_of_date: bool,
    pub checks: Vec<MachineCheckResult>,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct MachineCheckResult {
    /// The stable identifier, for example `os.docker`; `unknown` for the checks that this hub does
    /// not know.
    pub id: &'static str,
    pub title: &'static str,
    pub state: MachineCheckResultState,
    /// The support page of the check; null for `unknown`.
    pub help: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum MachineCheckResultState {
    Ok,
    Problem,
    CouldNotCheck,
    Unknown,
    OutOfDate,
}

/// What K1 serves of a kept report at `now`. `None` for a time out of range, which the K8 check refuses
/// before a report is kept.
#[must_use]
pub fn served(kept: &Received, now: DateTime<Utc>) -> Option<DeviceMachineCheck> {
    let report = &kept.report;
    let checked_at = DateTime::from_timestamp(report.checked_at, 0)?;
    let wrong_clock = checked_at - kept.received_at > AHEAD;
    let out_of_date = wrong_clock || now - checked_at > OUT_OF_DATE_AFTER;
    Some(DeviceMachineCheck {
        checked_at,
        out_of_date,
        checks: report
            .checks
            .iter()
            .map(|check| result(*check, out_of_date))
            .collect(),
    })
}

fn result(check: MachineCheck, out_of_date: bool) -> MachineCheckResult {
    let (id, title) = words(check.id);
    MachineCheckResult {
        id,
        title,
        state: match (check.id, check.state) {
            _ if out_of_date => MachineCheckResultState::OutOfDate,
            (MachineCheckId::Unknown, _) | (_, MachineCheckState::Unknown) => {
                MachineCheckResultState::Unknown
            }
            (_, MachineCheckState::Ok) => MachineCheckResultState::Ok,
            (_, MachineCheckState::Problem) => MachineCheckResultState::Problem,
            (_, MachineCheckState::CouldNotCheck) => MachineCheckResultState::CouldNotCheck,
        },
        help: (check.id != MachineCheckId::Unknown)
            .then(|| format!("{HELP}{}", id.replace('.', "-"))),
    }
}

/// The identifier and the title, the same as in the console (`crates/anima-osd/src/linux/check.rs`).
const fn words(id: MachineCheckId) -> (&'static str, &'static str) {
    match id {
        MachineCheckId::Docker => ("os.docker", "Docker"),
        MachineCheckId::Disk => ("os.disk", "Disk"),
        MachineCheckId::Memory => ("os.memory", "Memory"),
        MachineCheckId::Network => ("os.network", "Network"),
        MachineCheckId::PrivateLink => ("os.private-link", "Private link"),
        MachineCheckId::Updates => ("os.updates", "Updates"),
        MachineCheckId::WorkspaceImage => ("os.workspace-image", "Workspace image"),
        MachineCheckId::AgentSignIn => ("os.agent-sign-in", "Agent sign-in"),
        MachineCheckId::Clock => ("os.clock", "Clock"),
        MachineCheckId::Watchdog => ("os.watchdog", "Watchdog"),
        MachineCheckId::Unknown => ("unknown", "Checks that this hub does not know"),
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta, Utc};
    use daemon_core::wire::BatchMachineCheck;
    use serde_json::json;

    use super::{DeviceMachineCheck, MachineCheckResultState as State, Received, served};

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_797_478_800, 0).unwrap()
    }

    fn at(checked_at: DateTime<Utc>) -> DeviceMachineCheck {
        read(checked_at, now())
    }

    /// A report that came at `now()`, read at `later`.
    fn read(checked_at: DateTime<Utc>, later: DateTime<Utc>) -> DeviceMachineCheck {
        let report: BatchMachineCheck = serde_json::from_value(json!({
            "checkedAt": checked_at.timestamp(),
            "checks": [{ "id": "os.docker", "state": "problem" }, { "id": "os.disk", "state": "ok" },
                { "id": "os.clock", "state": "could_not_check" },
                { "id": "os.memory", "state": "later" }, { "id": "os.later", "state": "ok" }],
        }))
        .unwrap();
        let received_at = now();
        served(
            &Received {
                report,
                received_at,
            },
            later,
        )
        .unwrap()
    }

    fn states(report: &DeviceMachineCheck) -> Vec<State> {
        report.checks.iter().map(|check| check.state).collect()
    }

    #[test]
    fn aos_048_a_new_report_gives_each_state_and_an_unknown_word_is_never_ok() {
        let report = at(now() - TimeDelta::minutes(30));
        assert!(!report.out_of_date);
        assert_eq!(
            states(&report),
            [
                State::Problem,
                State::Ok,
                State::CouldNotCheck,
                State::Unknown,
                State::Unknown
            ]
        );
        assert_eq!(report.checks[4].help, None);
    }

    #[test]
    fn aos_048_an_old_report_or_one_from_the_future_has_no_ok() {
        for checked_at in [
            now() - TimeDelta::minutes(30) - TimeDelta::seconds(1),
            now() + TimeDelta::seconds(61),
        ] {
            let report = at(checked_at);
            assert!(report.out_of_date);
            assert_eq!(states(&report), [State::OutOfDate; 5]);
        }
        assert!(!at(now() + TimeDelta::seconds(60)).out_of_date);
        let ahead = now() + TimeDelta::hours(2);
        assert!(
            read(ahead, ahead).out_of_date,
            "the hub's clock reached a wrong time"
        );
    }

    /// The links that the console gives for the same identifiers (`os/control-contract.md`).
    #[test]
    fn aos_048_the_help_link_comes_from_the_identifier() {
        assert_eq!(
            at(now()).checks[0].help.as_deref(),
            Some("https://www.anima.ing/support#os-docker")
        );
    }
}
