use chrono::{SecondsFormat, TimeDelta, Utc};
use daemon_core::wire::{DeviceGeneration, DeviceReport, WorkState};
use serde_json::json;
use uuid::Uuid;

use super::{Completed, Journal, Work};

fn offered(lease: Uuid) -> serde_json::Value {
    json!({
        "id": Uuid::now_v7(),
        "type": "device_reclaim",
        "kind": "host",
        "attempt": 1,
        "lease": { "until": (Utc::now() + TimeDelta::seconds(90)).to_rfc3339_opts(SecondsFormat::Secs, true) },
        "limits": {
            "seconds": 600,
            "idleSeconds": 0,
            "memoryBytes": 0,
            "diskBytes": 0,
            "orphanSeconds": 0
        },
        "project": null,
        "secrets": [],
        "parameters": { "lease": lease, "generation": 4 },
    })
}

#[test]
fn th133_exact_terminal_receipt_survives_restart_and_stays_bound_to_its_enrollment() {
    use daemon_core::wire::{PhoneCleanupReceipt, PhoneRemoval};

    let home = tempfile::tempdir().expect("private isolated test home");
    let lease = Uuid::now_v7();
    let mut work = Work::claimed(offered(lease)).expect("known typed K10 work");
    let receipt = Completed {
        state: WorkState::Done,
        device: DeviceReport::PhoneClean {
            lease,
            generation: DeviceGeneration::try_from(4).expect("valid generation"),
            receipt: PhoneCleanupReceipt {
                id: Uuid::now_v7(),
                removed: vec![PhoneRemoval::App {
                    identifier: "ing.anima.fixture".into(),
                }],
            },
        },
    };
    work.complete = Some(receipt.clone());
    let first = Journal {
        directory: home.path().to_owned(),
        device: Uuid::now_v7(),
        origin: "https://first.invalid".to_owned(),
    };
    first.save(Some(&work)).expect("durable result");
    let reopened = first.clone();
    let recovered = reopened
        .load()
        .expect("read saved receipt")
        .expect("active job");
    assert_eq!(recovered.id, work.id);
    assert_eq!(recovered.attempt, work.attempt);
    assert_eq!(recovered.complete, Some(receipt));
    for wrong in [
        Journal {
            device: Uuid::now_v7(),
            ..first.clone()
        },
        Journal {
            origin: "https://other.invalid".to_owned(),
            ..first.clone()
        },
    ] {
        assert!(
            wrong.load().is_err(),
            "a different enrollment must not get that receipt"
        );
    }
    reopened.save(None).expect("acknowledgement cleared");
    assert!(first.load().expect("read new state").is_none());
}
