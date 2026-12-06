//! R-335: `anima key create --permission`.

use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data};

const TOKEN: &str = "login-token-for-key-tests";
const SECRET: &str = "anima_NewSecretNewSecretNewSecretNewSecretNew12";

fn keys() -> Vec<Value> {
    let text = include_str!("../../../../../../contracts/fixtures/phase3.json");
    let fixtures: Value = serde_json::from_str(text).expect("fixtures");
    fixtures["apiKeys"].as_array().expect("apiKeys").clone()
}

fn signed_in() -> Anima {
    Anima::new().with("ANIMA_TOKEN", TOKEN)
}

fn created(key: &Value) -> Value {
    data(json!({ "createApiKey": { "key": key, "secret": SECRET } }))
}

#[tokio::test]
async fn r_335_key_create_sends_each_permission_and_shows_it() {
    let hub = FakeHub::start().await;
    let mut key = keys()[0].clone();
    key["name"] = json!("tuner");
    key["scope"] = json!("WRITE");
    key["permissions"] = json!(["DEVICE_POLICY"]);
    hub.answer("KeyCreate", created(&key));
    let run = signed_in()
        .run(&[
            "key",
            "create",
            "--name",
            "tuner",
            "--for",
            "agent",
            "--scope",
            "write",
            "--permission",
            "device-policy",
            "--expires",
            "30d",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(
        hub.seen()[0].variables["input"]["permissions"],
        json!(["DEVICE_POLICY"])
    );
    assert_eq!(run.json()["key"]["permissions"], json!(["DEVICE_POLICY"]));

    let none = FakeHub::start().await;
    none.answer("KeyCreate", created(&keys()[0]));
    let run = signed_in()
        .run(&[
            "key",
            "create",
            "--name",
            "ci",
            "--for",
            "user",
            "--expires",
            "30d",
            "--hub",
            &none.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(none.seen()[0].variables["input"]["permissions"], json!([]));
}

#[tokio::test]
async fn r_335_key_create_refuses_a_permission_the_command_does_not_know() {
    let hub = FakeHub::start().await;
    let run = signed_in()
        .run(&[
            "key",
            "create",
            "--name",
            "x",
            "--for",
            "user",
            "--permission",
            "root",
            "--expires",
            "30d",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 2, "{run:?}");
    assert!(hub.seen().is_empty());
}
