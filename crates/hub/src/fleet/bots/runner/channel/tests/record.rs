use anima_runner_channel::{
    admission::Need,
    message::{Egress, Program, ProgramVersion, Version, from_runner::Ready},
};
use chrono::DateTime;

use super::{
    super::record::{Record, RunnerState},
    given,
};

fn ready(egress: &str, memory: u64) -> Ready {
    let mut value = given::ready(&[]);
    value["egress"] = egress.into();
    value["limits"]["memoryMib"] = memory.into();
    let Ok(anima_runner_channel::message::FromRunner::Ready(ready)) =
        anima_runner_channel::message::decode_from_runner(
            &serde_json::to_vec(&value).expect("json"),
        )
    else {
        panic!("a ready");
    };
    *ready
}

fn version() -> Version {
    Version::new("0.9.3").expect("a version")
}

fn at() -> chrono::DateTime<chrono::Utc> {
    DateTime::from_timestamp(1_800_000_000, 0).expect("a time")
}

#[test]
fn k12_12_a_hub_with_no_socket_has_no_runner() {
    let record = Record::new(false, Need::PLACEHOLDER);
    assert_eq!(record.state(), RunnerState::NotInstalled);
    assert_eq!(record.view().egress, Egress::Unknown);
}

#[test]
fn k12_12_a_runner_is_down_until_it_proved_itself_and_sent_ready() {
    let mut record = Record::new(true, Need::PLACEHOLDER);
    assert_eq!(record.state(), RunnerState::Down);
    record.admitted(version(), at());
    assert_eq!(record.state(), RunnerState::Down, "no ready yet");
    record.ready(ready("restricted", 2048));
    assert_eq!(record.state(), RunnerState::Ready);
    record.lost();
    assert_eq!(record.state(), RunnerState::Down);
}

#[test]
fn k12_2_4_and_9_the_route_out_and_the_size_decide_whether_it_takes_runs() {
    let mut record = Record::new(true, Need::PLACEHOLDER);
    record.admitted(version(), at());
    record.ready(ready("open", 2048));
    assert_eq!(record.state(), RunnerState::EgressOpen);
    record.ready(ready("unknown", 1024));
    assert_eq!(
        record.state(),
        RunnerState::TooSmall,
        "512 MiB for each of two slots"
    );
    record.ready(ready("unknown", 2048));
    assert_eq!(record.state(), RunnerState::Ready);
    assert_eq!(record.view().egress, Egress::Unknown);
}

#[test]
fn k12_11_a_refused_protocol_stays_visible_until_a_runner_is_admitted() {
    let mut record = Record::new(true, Need::PLACEHOLDER);
    record.mismatched(Version::new("2.0.0").expect("a version"), at());
    record.lost();
    assert_eq!(record.state(), RunnerState::VersionMismatch);
    assert_eq!(record.view().version.as_deref(), Some("2.0.0"));
    record.admitted(version(), at());
    assert_eq!(record.state(), RunnerState::Down);
}

#[test]
fn k12_12_the_view_shows_the_figures_and_the_programs_of_ready() {
    let mut record = Record::new(true, Need::PLACEHOLDER);
    record.admitted(version(), at());
    record.ready(ready("restricted", 2048));
    let view = record.view();
    assert_eq!(
        (view.slots, view.memory_mib, view.processors),
        (2, Some(2048), Some(1.0))
    );
    assert_eq!(view.seen_at, Some(at()));
    let installed: Vec<_> = view
        .programs
        .iter()
        .map(|p| (p.program, p.installed))
        .collect();
    assert_eq!(
        installed,
        vec![(Program::ClaudeCode, false), (Program::Codex, true)]
    );
    record.installed(ProgramVersion {
        program: Program::ClaudeCode,
        version: Version::new("2.3.1").expect("a version"),
    });
    assert!(
        record
            .view()
            .programs
            .iter()
            .all(|program| program.installed)
    );
}

#[test]
fn active_slots_follow_concurrent_runs_between_surveys() {
    use anima_runner_channel::message::{RunState, from_runner::State};
    let mut record = Record::new(true, Need::PLACEHOLDER);
    record.admitted(version(), at());
    record.ready(ready("restricted", 4096));
    let first = uuid::Uuid::now_v7();
    let second = uuid::Uuid::now_v7();
    for run in [first, second, first] {
        record.reported(&State {
            run,
            state: RunState::Running,
            cause: None,
        });
    }
    assert_eq!(record.view().active_runs, 2);
    record.ended(first);
    assert_eq!(record.view().active_runs, 1);
    record.reported(&State {
        run: second,
        state: RunState::Refused,
        cause: None,
    });
    assert_eq!(record.view().active_runs, 0);
}
