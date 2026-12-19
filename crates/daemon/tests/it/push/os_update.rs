//! R-905, K8 Section 4 `osUpdate`: only the daemon of Anima OS sends the report, in each batch,
//! and a `MALFORMED` batch leaves it out until the next read hands it over again.

use anima_daemon::push::Event;
use daemon_core::wire::{BatchOsUpdate, RefusalCode};

use super::feed;
use crate::fake_hub::{FakeHub, Reply};
use crate::kit::{at, rig, year};

fn report() -> BatchOsUpdate {
    serde_json::from_str(r#"{"release":"20261217033000","boot":"fallback"}"#).unwrap()
}

#[tokio::test]
async fn r_905_only_a_daemon_of_anima_os_sends_the_report() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    rig.pusher.accept(Event::OsUpdate(Some(report())));
    feed(&mut rig, 1, 2);
    rig.pusher.push_due(at(30)).await;
    rig.pusher.accept(Event::Distribution("debian".to_owned()));
    feed(&mut rig, 3, 2);
    rig.pusher.push_due(at(50)).await;
    for seen in hub.seen("push") {
        assert!(seen.body.get("osUpdate").is_none(), "{}", seen.body);
    }
}

#[tokio::test]
async fn r_905_the_report_rides_in_each_batch_until_one_is_malformed() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    rig.pusher.accept(Event::Distribution("anima".to_owned()));
    rig.pusher.accept(Event::OsUpdate(Some(report())));
    hub.queue_push([Reply::no_content(), Reply::refuse(RefusalCode::Malformed)]);
    for (first, now) in [(1, 30), (3, 50), (5, 70)] {
        feed(&mut rig, first, 2);
        rig.pusher.push_due(at(now)).await;
    }
    let pushes = hub.seen("push");
    let sent: Vec<bool> = pushes
        .iter()
        .map(|seen| seen.body.get("osUpdate").is_some())
        .collect();
    assert_eq!(sent, [true, true, false], "the refused report is left out");
    assert_eq!(
        pushes[0].body["osUpdate"],
        serde_json::json!({ "release": "20261217033000", "boot": "fallback" })
    );

    rig.pusher.accept(Event::OsUpdate(Some(report())));
    feed(&mut rig, 7, 2);
    rig.pusher.push_due(at(90)).await;
    assert!(
        hub.seen("push")[3].body.get("osUpdate").is_some(),
        "the next read"
    );
}
