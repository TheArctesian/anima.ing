use serde_json::{Value, json};

use super::{ACCOUNT, SERVER, TOKEN, answers, follows, server};
use crate::kit::fake_hub::{FakeHub, data};

const CODE: &str = "anima-install.1.Q2xhaW0.anima-invite.1.Y29kZQ.hub";

fn finds(hub: &FakeHub, servers: &Value) {
    answers(hub);
    hub.answer(
        "CloudFoundServers",
        data(json!({ "cloudFoundServers": servers })),
    );
}

fn found(id: &str) -> Value {
    json!({ "id": id, "name": "Web 1", "suggestedName": "web-1", "type": "cx23",
            "location": "fsn1", "state": "RUNNING", "address": "192.0.2.7", "device": null })
}

fn imports(hub: &FakeHub, install: &Value) {
    let device = (install.is_null()).then(|| json!({ "id": "device-1", "name": "old-web" }));
    let imported = json!({ "id": SERVER, "name": "web-1", "state": "JOINING", "device": device });
    hub.answer(
        "CloudServerImport",
        data(json!({ "importCloudServer": { "server": imported, "install": install } })),
    );
}

fn install() -> Value {
    json!({ "line": "(cd / && the line)", "code": CODE, "expiresAt": "2026-12-23T09:15:00Z" })
}

#[tokio::test]
async fn cvm_033_import_shows_the_line_apart_from_the_code() {
    let hub = FakeHub::start().await;
    finds(&hub, &json!([found("7")]));
    imports(&hub, &install());
    let run = (hub.operator(TOKEN))
        .run("cloud server import 'Web 1' --name shop")
        .await;
    run.succeeds();
    assert_eq!(run.stdout.trim(), CODE);
    assert!(run.stderr.contains("(cd / && the line)"), "{}", run.stderr);
    assert!(!run.stderr.contains(CODE), "{}", run.stderr);
    let input = json!({ "account": ACCOUNT, "server": "7", "name": "shop" });
    assert_eq!(hub.sent("CloudServerImport")["input"], input);
}

#[tokio::test]
async fn cvm_030_only_a_server_that_takes_an_install_gets_a_new_code() {
    let mut waits = server("JOINING", None);
    waits["providerId"] = json!("7");
    let hub = FakeHub::start().await;
    finds(&hub, &json!([]));
    follows(&hub, &waits);
    let run = hub.operator(TOKEN).run("cloud server import web-1").await;
    assert_eq!(run.code, 3, "{}", run.stderr);
    assert!(!hub.operations().contains(&"CloudServerImport".to_owned()));

    let hub = FakeHub::start().await;
    finds(&hub, &json!([]));
    imports(&hub, &install());
    waits["takesInstall"] = json!(true);
    follows(&hub, &waits);
    let run = hub.operator(TOKEN).run("cloud server import web-1").await;
    run.succeeds();
    assert_eq!(hub.sent("CloudServerImport")["input"]["server"], "7");
}

#[tokio::test]
async fn cvm_033_a_name_that_two_servers_have_imports_nothing() {
    let hub = FakeHub::start().await;
    finds(&hub, &json!([found("7"), found("8")]));
    let run = (hub.operator(TOKEN))
        .run("cloud server import 'Web 1'")
        .await;
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert!(!hub.operations().contains(&"CloudServerImport".to_owned()));
}

#[tokio::test]
async fn cvm_033_a_server_that_is_a_device_shows_it_and_forget_names_the_server() {
    let hub = FakeHub::start().await;
    finds(&hub, &json!([found("7")]));
    imports(&hub, &Value::Null);
    let run = hub.operator(TOKEN).run("cloud server import 7").await;
    run.succeeds();
    assert!(run.stdout.contains("old-web"), "{}", run.stdout);
    follows(&hub, &server("JOINED", None));
    hub.answer(
        "CloudServerForget",
        data(json!({ "forgetCloudServer": SERVER })),
    );
    let run = hub.operator(TOKEN).run("cloud server forget web-1").await;
    run.succeeds();
    assert_eq!(hub.sent("CloudServerForget"), json!({ "id": SERVER }));
}
