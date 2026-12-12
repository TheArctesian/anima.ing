//! The way back of a managed application (task H19; HOST-032, HOST-033; K10 Sections 6.4.9 and 7).
use daemon_core::wire::{
    ApplicationHealth, Cleanup, Limits, WorkKind, WorkOs, WorkResult, WorkState, WorkType,
};
use serde_json::json;

use super::{PVE, asked, device};
use crate::work::jobs::{
    hosting,
    model::{NewJob, Target},
    results,
};

const APPLICATION: &str = "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e";

fn back(parameters: serde_json::Value) -> NewJob {
    NewJob {
        work_type: WorkType::ApplicationBack,
        kind: WorkKind::Host,
        os: Some(WorkOs::Linux),
        architecture: None,
        target: Target::Host,
        parameters,
        limits: Limits {
            seconds: 600,
            idle_seconds: 1,
            memory_bytes: 1,
            disk_bytes: 1,
            orphan_seconds: 1,
        },
        machine: Some(device(PVE)),
        ..asked(WorkType::ApplicationBack)
    }
}

fn ended(health: Option<ApplicationHealth>, data_not_restored: Option<bool>) -> WorkResult {
    WorkResult {
        outcome: "succeeded".to_owned(),
        cause: None,
        seconds: 20,
        health,
        removed: None,
        data_not_restored,
        admission: None,
        cleanup: Cleanup {
            isolation: "none".to_owned(),
            checkout: "none".to_owned(),
            secrets: "none".to_owned(),
            keychain: "none".to_owned(),
        },
        model: None,
    }
}

#[test]
fn k10_6_4_9_the_hub_queues_a_way_back_with_the_images_only() {
    for parameters in [
        json!({ "application": APPLICATION }),
        json!({ "application": APPLICATION, "data": false }),
    ] {
        assert!(
            hosting::validate(&back(parameters.clone())).is_ok(),
            "{parameters}"
        );
    }
}

#[test]
fn k10_6_4_9_a_way_back_with_data_or_outside_its_limits_is_not_queued() {
    let refused = [
        back(json!({ "application": APPLICATION, "data": true })),
        back(json!({ "application": "00000000-0000-0000-0000-000000000000" })),
        back(json!({ "application": APPLICATION, "volumes": true })),
        NewJob {
            secrets: vec!["compose_file".to_owned()],
            ..back(json!({ "application": APPLICATION }))
        },
        NewJob {
            limits: Limits {
                seconds: 601,
                ..back(json!({})).limits
            },
            ..back(json!({ "application": APPLICATION }))
        },
        NewJob {
            machine: None,
            ..back(json!({ "application": APPLICATION }))
        },
    ];
    for job in refused {
        assert!(hosting::validate(&job).is_err(), "{}", job.parameters);
    }
}

#[test]
fn k10_7_a_done_way_back_keeps_its_health_and_whether_data_was_not_restored() {
    let result = ended(Some(ApplicationHealth::NoCheck), Some(true));
    let kept = results::host(&result, WorkState::Done, WorkType::ApplicationBack).unwrap();
    assert_eq!(kept.health, Some(ApplicationHealth::NoCheck));
    assert_eq!(kept.data_not_restored, Some(true));
}

#[test]
fn k10_7_a_done_way_back_without_its_health_or_its_data_member_is_malformed() {
    for result in [
        ended(None, Some(false)),
        ended(Some(ApplicationHealth::Healthy), None),
    ] {
        assert!(results::host(&result, WorkState::Done, WorkType::ApplicationBack).is_none());
    }
}

#[test]
fn k10_7_only_a_way_back_carries_data_not_restored() {
    let result = ended(Some(ApplicationHealth::Healthy), Some(true));
    let apply = results::host(&result, WorkState::Done, WorkType::ApplicationApply).unwrap();
    assert_eq!(apply.data_not_restored, None);
    let failed = WorkResult {
        outcome: "failed".to_owned(),
        cause: Some("step_failed".to_owned()),
        ..ended(None, Some(true))
    };
    let back = results::host(&failed, WorkState::Failed, WorkType::ApplicationBack).unwrap();
    assert_eq!(back.data_not_restored, None);
}
