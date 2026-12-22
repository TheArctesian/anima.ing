use serde_json::json;

use super::{ACCOUNT, SERVER, TOKEN, answers, follows, server};
use crate::kit::fake_hub::FakeHub;

const CREATE: &str = "cloud server create web-1 --location fsn1 --image ubuntu-24.04";

fn ordered(hub: &FakeHub) -> bool {
    hub.operations().contains(&"CloudServerCreate".to_owned())
}

#[tokio::test]
async fn cvm_030_create_says_the_price_and_waits_until_the_server_is_a_device() {
    let hub = FakeHub::start().await;
    answers(&hub);
    follows(&hub, &server("JOINED", None));
    let line = format!("{CREATE} --type cx23 --ssh-key 7 --yes");
    let run = hub.operator(TOKEN).run(&line).await;
    run.succeeds();
    assert!(run.stderr.contains("4.00 EUR a month"), "{}", run.stderr);
    assert!(run.stdout.contains("device-1"), "{}", run.stdout);
    let input = &hub.sent("CloudServerCreate")["input"];
    assert_eq!(input["account"], ACCOUNT);
    assert_eq!(input["type"], "cx23");
    assert_eq!(input["sshKeys"], json!(["7"]));
}

#[tokio::test]
async fn cvm_030_create_orders_nothing_with_no_yes_or_a_type_that_the_place_has_not() {
    let hub = FakeHub::start().await;
    answers(&hub);
    let unasked = (hub.operator(TOKEN))
        .run(&format!("{CREATE} --type cx23"))
        .await;
    assert_eq!(unasked.code, 2, "{}", unasked.stderr);
    let unknown = (hub.operator(TOKEN))
        .run(&format!("{CREATE} --type big --yes"))
        .await;
    assert_eq!(unknown.code, 2, "{}", unknown.stderr);
    assert!(!ordered(&hub));
}

#[tokio::test]
async fn cvm_030_a_server_that_failed_ends_with_the_fault_and_how_to_delete_it() {
    let hub = FakeHub::start().await;
    answers(&hub);
    follows(
        &hub,
        &server("FAILED", Some("It did not join in 30 minutes.")),
    );
    let run = (hub.operator(TOKEN))
        .run(&format!("{CREATE} --type cx23 --yes"))
        .await;
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(run.stderr.contains("30 minutes"), "{}", run.stderr);
    assert!(
        run.stderr.contains("anima cloud server delete web-1"),
        "{}",
        run.stderr
    );
}

#[tokio::test]
async fn cvm_030_yes_does_not_confirm_a_delete_and_the_exact_name_does() {
    let hub = FakeHub::start().await;
    answers(&hub);
    follows(&hub, &server("JOINED", None));
    for line in [
        "cloud server delete web-1 --yes",
        "cloud server delete web-1 --confirm WEB-1",
    ] {
        let run = hub.operator(TOKEN).run(line).await;
        assert_ne!(run.code, 0, "{line}");
    }
    assert!(!hub.operations().contains(&"CloudServerDelete".to_owned()));
    let run = (hub.operator(TOKEN))
        .run("cloud server delete web-1 --confirm web-1")
        .await;
    run.succeeds();
    assert_eq!(
        hub.sent("CloudServerDelete"),
        json!({ "id": SERVER, "confirm": "web-1" })
    );
}
