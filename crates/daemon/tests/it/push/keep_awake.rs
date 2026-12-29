//! K8 Section 15: a daemon that takes the setting says its state in each batch and follows the
//! mode of the answer.

use anima_daemon::keep_awake::Exchange;
use daemon_core::wire::KeepAwakeState;

use super::feed;
use crate::fake_hub::FakeHub;
use crate::kit::{at, rig, year};

#[tokio::test]
async fn only_a_daemon_with_a_state_sends_the_member_and_sends_it_in_each_batch() {
    let hub = FakeHub::start().await;
    let mut plain = rig(&hub, 1, year());
    feed(&mut plain, 1, 2);
    plain.pusher.push_due(at(30)).await;
    assert!(hub.seen("push")[0].body.get("keepAwake").is_none());

    let exchange = Exchange::default();
    let mut keeping = rig(&hub, 1, year());
    keeping.pusher = keeping.pusher.with_keep_awake(exchange.clone());
    for (state, first, now, text) in [
        (KeepAwakeState::Off, 1, 30, "off"),
        (KeepAwakeState::HeldIdle, 3, 50, "held_idle"),
    ] {
        exchange.report(state);
        feed(&mut keeping, first, 2);
        keeping.pusher.push_due(at(now)).await;
        let sent = hub.seen("push").pop().unwrap().body;
        assert_eq!(sent["keepAwake"], serde_json::json!({ "state": text }));
    }
}
