//! `networkInterfaces` (K8 Section 4; RA-075, TRL-004).

use anima_daemon::push::Event;
use daemon_core::wire::{BatchInterface, BatchInterfaceKind, RefusalCode};

use crate::fake_hub::{FakeHub, Reply};
use crate::kit::{at, points, rig, year};

fn feed(rig: &mut crate::kit::Rig, first: i64, count: i64) {
    for point in points(first, count) {
        rig.pusher.accept(Event::Point(point));
    }
}

fn interfaces_of(hub: &FakeHub) -> Vec<Option<serde_json::Value>> {
    hub.seen("push")
        .iter()
        .map(|seen| seen.body.get("networkInterfaces").cloned())
        .collect()
}

fn desktop() -> Vec<BatchInterface> {
    vec![BatchInterface {
        kind: BatchInterfaceKind::Wired,
        mac: Some("3c:22:fb:aa:bb:cc".to_owned()),
        ipv4: vec!["192.168.1.20/24".to_owned()],
        default_route: true,
    }]
}

#[tokio::test]
async fn ra_075_the_interfaces_go_in_the_next_batch_and_are_kept_until_one_is_accepted() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    hub.queue_push([Reply::json(500, "")]);
    rig.pusher.accept(Event::NetworkInterfaces(desktop()));
    feed(&mut rig, 1, 2);
    rig.pusher.push_due(at(30)).await;
    rig.pusher.push_due(at(40)).await;
    feed(&mut rig, 3, 1);
    rig.pusher.push_due(at(50)).await;
    let expected = serde_json::json!([{
        "kind": "wired", "mac": "3c:22:fb:aa:bb:cc", "ipv4": ["192.168.1.20/24"], "defaultRoute": true
    }]);
    assert_eq!(
        interfaces_of(&hub),
        [Some(expected.clone()), Some(expected), None],
        "sent again after the 500, cleared after the 204"
    );
}

#[tokio::test]
async fn ra_075_refused_interfaces_wait_for_the_next_change() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    hub.queue_push([Reply::refuse(RefusalCode::Malformed)]);
    rig.pusher.accept(Event::NetworkInterfaces(desktop()));
    feed(&mut rig, 1, 2);
    rig.pusher.push_due(at(30)).await;
    feed(&mut rig, 3, 1);
    rig.pusher.push_due(at(40)).await;
    let pushes = interfaces_of(&hub);
    assert_eq!(pushes.len(), 2);
    assert_eq!(pushes[1], None, "the refused list did not ride along again");
}
