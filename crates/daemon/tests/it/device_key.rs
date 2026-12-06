//! The key of the device at a daemon that enrolled before task W7 (K8 Section 12,
//! R-NEW-w7hubid): it learns the identity of its hub from an accepted push, then gives its key.

use anima_daemon::device_key::KeyStore;
use anima_daemon::push::Event;
use daemon_core::device_key::Proof;
use daemon_core::wire::DeviceKeyRequest;
use uuid::Uuid;

use crate::fake_hub::{FakeHub, Reply};
use crate::kit::{at, device, points, rig, year};

#[tokio::test]
async fn w7_a_daemon_enrolled_before_keys_gives_its_key_once_a_push_names_the_hub() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    rig.pusher = rig.pusher.with_device_key(KeyStore::open(&rig.home));
    let identity = Uuid::now_v7();
    hub.queue_push([Reply::json(200, &format!(r#"{{"hub":"{identity}"}}"#))]);
    hub.queue_key(Reply::json(
        200,
        &format!(r#"{{"hub":"{identity}","state":"waiting"}}"#),
    ));
    for point in points(1, 2) {
        rig.pusher.accept(Event::Point(point));
    }

    rig.pusher.push_due(at(30)).await;
    let before = hub.seen("device-key").len();
    rig.pusher.push_due(at(90)).await;

    assert_eq!(before, 0, "no key before the hub is known");
    let offered = hub.seen("device-key");
    assert_eq!(offered.len(), 1);
    let asked: DeviceKeyRequest = serde_json::from_value(offered[0].body.clone()).unwrap();
    assert_eq!(asked.device, device());
    let proof = Proof::Add {
        device: device(),
        hub: identity,
    };
    assert!(asked.key.proves(&proof), "the proof names the hub");
    let record = KeyStore::open(&rig.home).record().unwrap();
    assert_eq!(record.hub, Some(identity));
}
