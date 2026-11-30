use chrono::TimeDelta;
use daemon_core::wire::DaemonToken;
use uuid::Uuid;

use super::super::ScreenSharing;
use super::super::krfbrc::{self, stored_password, with_password};
use super::super::password::ALPHABET;
use super::{Computer, FakeHub, ask, device, now};
use crate::keys::keeper::Asking;

#[tokio::test]
async fn lvs_002_to_005_a_request_sets_krfb_up_once_and_tells_the_hub_the_password() {
    let computer = Computer::new(true, 0);
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));
    let request = Uuid::from_u128(42);

    sharing.follow(&asking, Some(ask(request)), now()).await;
    sharing.follow(&asking, Some(ask(request)), now()).await;

    let bodies = hub.bodies();
    assert_eq!(
        bodies.len(),
        1,
        "one setup and one report for one request: {bodies:?}"
    );
    let body = &bodies[0];
    assert_eq!(body["device"], device().to_string());
    assert_eq!(body["request"], request.to_string());
    assert_eq!(body["outcome"], "set");
    let password = body["password"].as_str().unwrap();
    assert_eq!(password.len(), 8);
    assert!(password.bytes().all(|byte| ALPHABET.contains(&byte)));

    let host = computer.host();
    let written = krfbrc::read(&host.krfbrc()).unwrap();
    assert_eq!(
        stored_password(&written).as_deref().map(String::as_str),
        Some(password)
    );
    let unit = std::fs::read_to_string(host.unit_file()).unwrap();
    assert!(
        unit.contains("QT_PLUGIN_PATH"),
        "krfb 23.08 gets the patched plugin: {unit}"
    );
    assert_eq!(
        computer.calls(),
        "--user daemon-reload\n--user enable krfb.service\n--user restart krfb.service\n"
    );
    assert!(
        !sharing.drifted(),
        "krfb holds the password the daemon wrote"
    );
}

#[tokio::test]
async fn lvs_004_an_existing_unit_is_stopped_before_krfbrc_changes_and_kept() {
    let computer = Computer::new(true, 0);
    let host = computer.host();
    std::fs::create_dir_all(host.unit_file().parent().unwrap()).unwrap();
    std::fs::write(host.unit_file(), "[Service]\nExecStart=/usr/bin/krfb\n").unwrap();
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(host.clone()));

    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;

    assert_eq!(hub.bodies()[0]["outcome"], "set");
    assert_eq!(
        computer.calls(),
        "--user stop krfb.service\n--user restart krfb.service\n"
    );
    assert_eq!(
        std::fs::read_to_string(host.unit_file()).unwrap(),
        "[Service]\nExecStart=/usr/bin/krfb\n"
    );
}

#[tokio::test]
async fn lvs_002_a_computer_with_no_krfb_reports_no_server_with_no_password() {
    let computer = Computer::new(false, 0);
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));

    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;

    let bodies = hub.bodies();
    assert_eq!(
        bodies,
        [
            serde_json::json!({ "device": device(), "request": Uuid::from_u128(1), "outcome": "no_server" })
        ]
    );
    assert_eq!(computer.calls(), "");
}

#[tokio::test]
async fn lvs_005_a_failed_restart_reports_failed_with_no_password() {
    let computer = Computer::new(true, 1);
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));

    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;

    let bodies = hub.bodies();
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0]["outcome"], "failed");
    assert!(bodies[0].get("password").is_none(), "{:?}", bodies[0]);
}

#[tokio::test]
async fn lvs_006_a_set_for_a_request_that_is_not_open_goes_again_as_the_replacement() {
    let computer = Computer::new(true, 0);
    let (hub, client) = FakeHub::start(true).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));

    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;

    let bodies = hub.bodies();
    assert_eq!(bodies.len(), 2, "{bodies:?}");
    assert_eq!(bodies[1]["request"], serde_json::Value::Null);
    assert_eq!(bodies[0]["password"], bodies[1]["password"]);
}

#[tokio::test]
async fn lvs_006_a_changed_krfb_password_is_replaced_with_no_request() {
    let computer = Computer::new(true, 0);
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let host = computer.host();
    let mut sharing = ScreenSharing::open(&computer.home(), Some(host.clone()));
    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;
    sharing.follow(&asking, None, now()).await;
    assert_eq!(hub.bodies().len(), 1, "no drift, no report");

    let text = krfbrc::read(&host.krfbrc()).unwrap();
    krfbrc::replace(&host.krfbrc(), &with_password(&text, "Zzzz2222")).unwrap();
    assert!(sharing.drifted());
    sharing
        .follow(&asking, None, now() + TimeDelta::minutes(1))
        .await;
    assert_eq!(
        hub.bodies().len(),
        1,
        "the check waits 10 minutes after the last one"
    );
    sharing
        .follow(&asking, None, now() + TimeDelta::minutes(11))
        .await;

    let bodies = hub.bodies();
    assert_eq!(bodies.len(), 2, "{bodies:?}");
    assert_eq!(bodies[1]["request"], serde_json::Value::Null);
    assert_eq!(bodies[1]["outcome"], "set");
    assert!(!sharing.drifted());
}

#[tokio::test]
async fn lvs_006_a_daemon_that_never_set_a_password_sees_no_drift() {
    let computer = Computer::new(true, 0);
    let sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));
    assert!(!sharing.drifted());
}
