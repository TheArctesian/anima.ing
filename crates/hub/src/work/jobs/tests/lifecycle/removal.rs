use daemon_core::wire::{Freed, Removed, WorkKind, WorkState, WorkType};
use serde_json::json;

use super::{JOB, PVE, State, after, at, device, lifecycle, queued, report};

#[test]
fn h107_completion_drops_an_unrequested_volume_count_and_preserves_measured_zero() {
    let mut queued = queued(WorkType::ApplicationRemove);
    queued.asked.kind = WorkKind::Host;
    let active = lifecycle::claimed(&queued, device(PVE), at(0));
    let mut finishing = after(
        &active,
        &[
            WorkState::Preparing,
            WorkState::Running,
            WorkState::Finishing,
        ],
    );
    let mut done = report(WorkState::Done);
    let result = done.result.as_mut().unwrap();
    result.cleanup.isolation = "none".to_owned();
    result.cleanup.checkout = "none".to_owned();
    result.cleanup.secrets = "none".to_owned();
    result.removed = Some(Removed {
        containers: Freed { count: 2, bytes: 0 },
        volumes: Some(Freed { count: 0, bytes: 0 }),
        ..Removed::default()
    });
    for (requested, expected) in [(false, None), (true, Some(0))] {
        finishing.asked.parameters =
            json!({"application": JOB, "volumes": requested, "images":false});
        let ended = lifecycle::reported(&finishing, device(PVE), &done, at(35)).unwrap();
        assert_eq!(ended.state, State::Done);
        let removed = ended.result.unwrap().removed.unwrap();
        assert_eq!(removed.containers.count, 2);
        assert_eq!(removed.volumes.map(|value| value.count), expected);
    }
}
