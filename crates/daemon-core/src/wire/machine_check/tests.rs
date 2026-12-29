//! K8 Section 4, `machineCheck` (R-NEW-machinecheck; AOS-048).

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::wire::{
    Accepted, Batch, BatchMachineCheck, DaemonBuild, MachineCheckId, MachineCheckState,
    RefusalCode, Updater,
};

const BATCH: &str = include_str!("../tests/k8/batch.json");
const AT: i64 = 1_797_478_200;

fn checked(updater: Option<Updater>, member: &Value) -> Result<Accepted, RefusalCode> {
    let now: DateTime<Utc> = "2026-11-08T10:00:30Z".parse().unwrap();
    let device: Uuid = "0192f5c4-6f1e-7a3b-9c2d-5e8f1a2b3c4d".parse().unwrap();
    let mut batch: Value = serde_json::from_str(BATCH).unwrap();
    batch["machineCheck"] = member.clone();
    let mut batch: Batch = serde_json::from_value(batch).unwrap();
    batch.daemon_build = updater.map(|updater| DaemonBuild {
        version_known: false,
        commit: None,
        architecture: "x86_64".to_owned(),
        updater,
    });
    batch.check(device, now)
}

fn member(checks: &Value) -> Value {
    json!({ "checkedAt": AT, "checks": checks })
}

fn kept(checks: &Value) -> Value {
    let accepted = checked(Some(Updater::AnimaOs), &member(checks)).unwrap();
    serde_json::to_value(accepted.machine_check.unwrap()).unwrap()
}

#[test]
fn aos_048_the_identifiers_states_and_time_arrive_as_they_were_sent() {
    let all = json!([
        { "id": "os.docker", "state": "problem" },
        { "id": "os.disk", "state": "ok" },
        { "id": "os.memory", "state": "ok" },
        { "id": "os.network", "state": "ok" },
        { "id": "os.private-link", "state": "could_not_check" },
        { "id": "os.updates", "state": "ok" },
        { "id": "os.workspace-image", "state": "ok" },
        { "id": "os.agent-sign-in", "state": "could_not_check" },
        { "id": "os.clock", "state": "ok" },
        { "id": "os.watchdog", "state": "ok" },
    ]);
    assert_eq!(kept(&all), member(&all));
}

/// The privacy limit: nothing that the fixed lists do not hold passes this type.
#[test]
fn aos_048_no_text_of_a_machine_is_kept() {
    let kept = kept(&json!([
        { "id": "os.docker", "state": "problem", "reason": "secret-host", "help": "secret-host" },
        { "id": "secret-host", "state": "ok" },
        { "id": "/home/secret-host", "state": "ok" },
        { "id": "os.disk", "state": "secret-host" },
    ]));
    assert!(!kept.to_string().contains("secret-host"), "{kept}");
    assert_eq!(
        kept["checks"],
        json!([
            { "id": "os.docker", "state": "problem" },
            { "id": "os.disk", "state": "unknown" },
            { "id": "unknown", "state": "unknown" },
        ]),
        "a check that this side does not know is one entry, and it is never ok"
    );
}

#[test]
fn aos_048_only_a_daemon_of_anima_os_may_send_the_member() {
    let sent = member(&json!([{ "id": "os.disk", "state": "ok" }]));
    for updater in [None, Some(Updater::Unit), Some(Updater::None)] {
        assert_eq!(checked(updater, &sent), Err(RefusalCode::Malformed));
    }
}

#[test]
fn aos_048_a_member_out_of_its_limits_is_malformed() {
    let many: Vec<Value> = (0..33)
        .map(|_| json!({ "id": "os.later", "state": "ok" }))
        .collect();
    let twice =
        json!([{ "id": "os.disk", "state": "ok" }, { "id": "os.disk", "state": "problem" }]);
    let cases = [
        ("no check", member(&json!([]))),
        ("33 checks", member(&json!(many))),
        ("one identifier twice", member(&twice)),
        (
            "a time before 1970",
            json!({ "checkedAt": -1, "checks": [{ "id": "os.disk", "state": "ok" }] }),
        ),
    ];
    for (case, sent) in cases {
        assert_eq!(
            checked(Some(Updater::AnimaOs), &sent),
            Err(RefusalCode::Malformed),
            "{case}"
        );
    }
}

#[test]
fn aos_048_a_word_of_a_later_side_reads_as_unknown() {
    let later: BatchMachineCheck =
        serde_json::from_value(member(&json!([{ "id": "os.later", "state": "later" }]))).unwrap();
    assert_eq!(later.checks[0].id, MachineCheckId::Unknown);
    assert_eq!(later.checks[0].state, MachineCheckState::Unknown);
}
