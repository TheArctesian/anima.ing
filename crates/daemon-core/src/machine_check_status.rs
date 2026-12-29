//! The `machineCheck` member that the output of `anima-osd check --states` gives (AOS-048,
//! R-NEW-machinecheck, K8 Section 4). The output is the device's own text, so it is parsed, never
//! trusted: only an identifier and a state of the fixed lists pass, and each other word becomes
//! `unknown`. Pure: the clock is a parameter (CQ-021).

use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::wire::{BatchMachineCheck, MachineCheck, MachineCheckId, MachineCheckState};

/// The form of the output that this side reads.
const SCHEMA: u8 = 1;

#[derive(Deserialize)]
struct Report {
    schema: u8,
    checks: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: MachineCheckId,
    state: String,
}

/// The member of `output`, made at `now`. `None` when the output is not a report of the known
/// schema, or when it does not keep K8 Section 4.
#[must_use]
pub fn report(output: &[u8], now: DateTime<Utc>) -> Option<BatchMachineCheck> {
    let report: Report = serde_json::from_slice(output).ok()?;
    if report.schema != SCHEMA {
        return None;
    }
    let member = BatchMachineCheck {
        checked_at: now.timestamp(),
        checks: report
            .checks
            .iter()
            .map(|entry| MachineCheck {
                id: entry.id,
                state: state(&entry.state),
            })
            .collect(),
    };
    member.fits().then(|| member.accepted())
}

fn state(word: &str) -> MachineCheckState {
    match word {
        "ok" => MachineCheckState::Ok,
        "problem" => MachineCheckState::Problem,
        "could-not-check" => MachineCheckState::CouldNotCheck,
        _ => MachineCheckState::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use serde_json::json;

    use super::report;

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_797_478_200, 0).unwrap()
    }

    #[test]
    fn aos_048_the_report_becomes_identifiers_states_and_the_time_of_the_read() {
        let output = br#"{"schema":1,"checks":[{"id":"os.docker","state":"problem"},
            {"id":"os.clock","state":"could-not-check"},{"id":"os.disk","state":"ok"},
            {"id":"os.memory","state":"fine at /persist/x"},{"id":"os.later","state":"ok"}]}"#;
        assert_eq!(
            serde_json::to_value(report(output, now()).unwrap()).unwrap(),
            json!({ "checkedAt": 1_797_478_200, "checks": [
                { "id": "os.docker", "state": "problem" },
                { "id": "os.clock", "state": "could_not_check" },
                { "id": "os.disk", "state": "ok" },
                { "id": "os.memory", "state": "unknown" },
                { "id": "unknown", "state": "unknown" },
            ] })
        );
    }

    #[test]
    fn aos_048_an_output_in_another_form_gives_no_member() {
        for output in [
            &b""[..],
            b"check needs root",
            br#"{"schema":2,"checks":[{"id":"os.disk","state":"ok"}]}"#,
            br#"{"schema":1,"checks":[]}"#,
            br#"{"schema":1,"checks":[{"id":"os.disk"}]}"#,
        ] {
            assert_eq!(report(output, now()), None);
        }
    }
}
