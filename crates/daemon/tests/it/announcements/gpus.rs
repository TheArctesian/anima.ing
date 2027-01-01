//! K8 Section 4, R-098.

use anima_daemon::push::Event;
use daemon_core::wire::RefusalCode;

use crate::fake_hub::{FakeHub, Reply};
use crate::kit::{at, points, rig, year};

fn feed(rig: &mut crate::kit::Rig, first: i64, count: i64) {
    for point in points(first, count) {
        rig.pusher.accept(Event::Point(point));
    }
}

fn gpu_list() -> Vec<daemon_core::wire::BatchGpu> {
    vec![daemon_core::wire::BatchGpu {
        index: 0,
        name: "RTX A5000".to_owned(),
        vendor: daemon_core::wire::GpuVendor::Nvidia,
        has_vram: true,
    }]
}

fn gpus_of(hub: &FakeHub) -> Vec<Option<serde_json::Value>> {
    hub.seen("push")
        .iter()
        .map(|seen| seen.body.get("gpus").cloned())
        .collect()
}

fn expected_gpus() -> serde_json::Value {
    serde_json::json!([{ "index": 0, "name": "RTX A5000", "vendor": "nvidia", "hasVram": true }])
}

#[tokio::test]
async fn k8_4_a_discovery_that_found_no_gpu_sends_an_empty_list_once() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    rig.pusher.accept(Event::Gpus(Vec::new()));
    feed(&mut rig, 1, 1);
    rig.pusher.push_due(at(20)).await;
    feed(&mut rig, 2, 1);
    rig.pusher.push_due(at(30)).await;
    assert_eq!(gpus_of(&hub), [Some(serde_json::json!([])), None]);
}

/// Index 64 is past K8's 63; a resent list would sink every batch until the next discovery.
#[tokio::test]
async fn k8_4_a_refused_gpu_list_is_not_resent_with_every_batch() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    hub.queue_push([
        Reply::refuse(RefusalCode::Malformed),
        Reply::refuse(RefusalCode::Malformed),
    ]);
    rig.pusher
        .accept(Event::Gpus(vec![daemon_core::wire::BatchGpu {
            index: 64,
            name: "GPU".to_owned(),
            vendor: daemon_core::wire::GpuVendor::Nvidia,
            has_vram: true,
        }]));
    feed(&mut rig, 1, 3);
    rig.pusher.push_due(at(40)).await;
    feed(&mut rig, 4, 2);
    rig.pusher.push_due(at(60)).await;
    let pushes = gpus_of(&hub);
    assert_eq!(pushes.len(), 2);
    assert_eq!(
        pushes[1], None,
        "the refused gpus list rode along again, so this batch was dropped too"
    );
}

#[tokio::test]
async fn k8_4_the_gpu_list_is_sent_again_with_a_smaller_batch_after_too_large() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    hub.queue_push([Reply::refuse(RefusalCode::TooLarge)]);
    rig.pusher.accept(Event::Gpus(gpu_list()));
    feed(&mut rig, 1, 4);
    rig.pusher.push_due(at(50)).await;
    assert_eq!(
        gpus_of(&hub),
        [Some(expected_gpus()), Some(expected_gpus()), None]
    );
}
