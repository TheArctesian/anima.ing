//! `anima code bot make` and `change` with `--any-device` (THR-291, task TH221).

use serde_json::{Value, json};

use super::{PROJECT, REPOSITORY, bot, listed, sent, signed_in};
use crate::kit::fake_hub::{FakeHub, data};

#[tokio::test]
async fn thr_291_bot_make_any_device_sends_no_place_and_refuses_a_node_with_it() {
    let hub = FakeHub::start().await;
    let mut anywhere = bot("WAITING", 1);
    anywhere["place"] = json!({ "anyDevice": true, "deviceId": null, "folder": null });
    hub.answer("BotMake", data(json!({ "makeBot": anywhere })));
    let make = |extra: &'static [&'static str]| {
        let origin = hub.origin.clone();
        async move {
            let mut args = vec![
                "code",
                "bot",
                "make",
                "--name",
                "nightly",
                "--program",
                "codex",
                "--project",
                PROJECT,
                "--repository",
                REPOSITORY,
                "--instructions",
                "Fix tests.",
                "--events",
                "mention",
                "--any-device",
                "--hub",
                &origin,
            ];
            args.extend_from_slice(extra);
            signed_in().run(&args).await
        }
    };
    let refused = make(&["--device", "device-1", "--folder", "/srv/app"]).await;
    assert_ne!(refused.code, 0, "{refused:?}");
    assert_eq!(
        sent(&hub, "BotMake"),
        Value::Null,
        "a refused flag sends nothing"
    );
    let run = make(&[]).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(run.stdout.contains("any device"), "{}", run.stdout);
    let input = &sent(&hub, "BotMake")["input"];
    assert_eq!(input["anyDevice"], true, "{input}");
    assert!(input["place"].is_null(), "{input}");
}

#[tokio::test]
async fn thr_291_bot_change_moves_a_bot_to_any_device_and_back_to_a_node() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let mut node = bot("WAITING", 3);
    node["place"] = json!({ "anyDevice": false, "deviceId": "device-1", "folder": "/srv/app" });
    hub.answer("BotGet", data(json!({ "bot": node })));
    hub.answer("BotChange", data(json!({ "changeBot": bot("WAITING", 4) })));
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "change",
            "nightly",
            "--any-device",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let input = &sent(&hub, "BotChange")["input"];
    assert_eq!(input["anyDevice"], true, "{input}");
    assert!(input["place"].is_null(), "{input}");
}

#[tokio::test]
async fn thr_291_bot_change_keeps_any_device_when_another_field_changes() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let mut anywhere = bot("WAITING", 3);
    anywhere["place"] = json!({ "anyDevice": true, "deviceId": null, "folder": null });
    hub.answer("BotGet", data(json!({ "bot": anywhere })));
    hub.answer("BotChange", data(json!({ "changeBot": bot("WAITING", 4) })));
    let run = signed_in()
        .run(&[
            "code",
            "bot",
            "change",
            "nightly",
            "--workers",
            "1",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let input = &sent(&hub, "BotChange")["input"];
    assert_eq!(input["anyDevice"], true, "{input}");
    assert!(input["place"].is_null(), "{input}");
    assert_eq!(input["workers"], 1);
}
