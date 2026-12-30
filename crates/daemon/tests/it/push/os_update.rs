//! R-905, AOS-048, K8 Section 4 `osUpdate` and `machineCheck`: only the daemon of Anima OS sends the
//! two reports, in each batch, and a `MALFORMED` batch leaves them out until the next read.

use anima_daemon::push::Event;
use daemon_core::wire::{BatchMachineCheck, BatchOsUpdate, RefusalCode};
use serde_json::json;

use super::feed;
use crate::fake_hub::{FakeHub, Reply};
use crate::kit::{at, rig, year};

fn report() -> BatchOsUpdate {
    serde_json::from_str(r#"{"release":"20261217033000","boot":"fallback"}"#).unwrap()
}

fn checks() -> BatchMachineCheck {
    serde_json::from_value(json!({ "checkedAt": 1_797_478_200,
        "checks": [{ "id": "os.docker", "state": "problem" }] }))
    .unwrap()
}

#[tokio::test]
async fn r_905_aos_048_only_a_daemon_of_anima_os_sends_the_reports() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    rig.pusher.accept(Event::OsUpdate(Some(report())));
    rig.pusher.accept(Event::MachineCheck(Some(checks())));
    feed(&mut rig, 1, 2);
    rig.pusher.push_due(at(30)).await;
    rig.pusher.accept(Event::Distribution("debian".to_owned()));
    feed(&mut rig, 3, 2);
    rig.pusher.push_due(at(50)).await;
    for seen in hub.seen("push") {
        for member in ["osUpdate", "machineCheck"] {
            assert!(seen.body.get(member).is_none(), "{}", seen.body);
        }
    }
}

#[tokio::test]
async fn r_905_aos_048_the_reports_ride_in_each_batch_until_one_is_malformed() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    rig.pusher.accept(Event::Distribution("anima".to_owned()));
    rig.pusher.accept(Event::OsUpdate(Some(report())));
    rig.pusher.accept(Event::MachineCheck(Some(checks())));
    hub.queue_push([Reply::no_content(), Reply::refuse(RefusalCode::Malformed)]);
    for (first, now) in [(1, 30), (3, 50), (5, 70)] {
        feed(&mut rig, first, 2);
        rig.pusher.push_due(at(now)).await;
    }
    let pushes = hub.seen("push");
    for member in ["osUpdate", "machineCheck"] {
        let sent: Vec<bool> = pushes
            .iter()
            .map(|seen| seen.body.get(member).is_some())
            .collect();
        assert_eq!(
            sent,
            [true, true, false],
            "the refused {member} is left out"
        );
    }
    assert_eq!(
        pushes[0].body["osUpdate"],
        json!({ "release": "20261217033000", "boot": "fallback" })
    );
    assert_eq!(
        pushes[0].body["machineCheck"],
        json!({ "checkedAt": 1_797_478_200,
            "checks": [{ "id": "os.docker", "state": "problem" }] })
    );

    rig.pusher.accept(Event::OsUpdate(Some(report())));
    rig.pusher.accept(Event::MachineCheck(Some(checks())));
    feed(&mut rig, 7, 2);
    rig.pusher.push_due(at(90)).await;
    for member in ["osUpdate", "machineCheck"] {
        assert!(
            hub.seen("push")[3].body.get(member).is_some(),
            "the next read of {member}"
        );
    }
}

/// The hub reads a batch without the reports as "none", so the batch of a late inventory has them.
#[tokio::test]
async fn r_905_aos_048_the_batch_of_a_late_inventory_has_the_reports() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    let inventory = |version: String| {
        let value = json!({ "architecture": "x86_64", "os": "linux", "osVersion": version,
            "tools": [], "buildTargets": [] });
        Event::Inventory(serde_json::from_value(value).unwrap())
    };
    rig.pusher.accept(Event::Distribution("anima".to_owned()));
    rig.pusher.accept(Event::OsUpdate(Some(report())));
    rig.pusher.accept(Event::MachineCheck(Some(checks())));
    rig.pusher.accept(inventory("1".repeat(512 * 1024)));
    feed(&mut rig, 1, 2);
    rig.pusher.push_due(at(30)).await;
    rig.pusher.accept(inventory("1".to_owned()));
    rig.pusher.push_due(at(50)).await;
    let late = &hub.seen("push")[1].body;
    for member in ["inventory", "osUpdate", "machineCheck"] {
        assert!(late.get(member).is_some(), "{member}: {late}");
    }
}
