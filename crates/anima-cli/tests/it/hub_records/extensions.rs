//! EXT-011, EXT-012, CMD-024.

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};

fn extension(key: &str, on: bool, needs: &[&str], needed_by: &[&str]) -> Value {
    json!({
        "key": key, "name": key, "dataClass": "B", "built": true, "fixed": false, "on": on,
        "needs": needs, "worksWith": [], "neededBy": needed_by,
        "navigation": { "group": "WORK", "label": key, "route": format!("/{key}") },
        "changedAt": null,
    })
}

fn listed() -> Vec<Value> {
    vec![
        extension("projects", false, &["integrations"], &[]),
        extension("integrations", false, &[], &[]),
        extension("links", true, &["projects"], &[]),
    ]
}

#[tokio::test]
async fn ext_011_extension_list_prints_the_k1_value_with_json() {
    let hub = FakeHub::start().await;
    hub.answer("ExtensionList", data(json!({ "extensions": listed() })));
    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension list --json")
        .await;
    run.succeeds();
    assert_eq!(run.json(), json!(listed()));

    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension list")
        .await;
    let row = run
        .stdout
        .lines()
        .find(|line| line.starts_with("projects"))
        .expect("a row");
    assert!(row.contains("off") && row.contains("integrations"), "{row}");
}

#[tokio::test]
async fn ext_011_extension_on_names_what_it_also_turns_on_and_asks_unless_yes() {
    let hub = FakeHub::start().await;
    hub.answer("ExtensionList", data(json!({ "extensions": listed() })));
    let mut after = listed();
    after[0]["on"] = json!(true);
    hub.answer("ExtensionSet", data(json!({ "setExtension": after })));

    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension on projects")
        .await;
    run.exits(2);
    run.says("--yes");
    assert!(
        hub.seen()
            .iter()
            .all(|seen| seen.operation != "ExtensionSet"),
        "nothing was set"
    );

    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension on projects --yes --json")
        .await;
    run.succeeds();
    assert_eq!(run.json()[0]["on"], true);
    let set = hub.seen().pop().expect("a request");
    assert_eq!(set.operation, "ExtensionSet");
    assert_eq!(set.variables, json!({ "key": "projects", "on": true }));
}

#[tokio::test]
async fn ext_011_extension_on_prints_a_row_for_each_extension_that_changed() {
    let hub = FakeHub::start().await;
    hub.answer("ExtensionList", data(json!({ "extensions": listed() })));
    let mut changed = listed();
    changed[0]["on"] = json!(true);
    changed.truncate(1);
    hub.answer("ExtensionSet", data(json!({ "setExtension": changed })));

    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension on projects --yes")
        .await;

    run.succeeds();
    let row = run.stdout.lines().find(|line| line.starts_with("projects"));
    assert!(row.is_some_and(|row| row.contains("on")), "{}", run.stdout);
}

#[tokio::test]
async fn ext_011_extension_on_when_nothing_changed_says_so_and_json_is_the_hub_answer() {
    let hub = FakeHub::start().await;
    let mut already = listed();
    already[0]["on"] = json!(true);
    hub.answer("ExtensionList", data(json!({ "extensions": already })));
    hub.answer("ExtensionSet", data(json!({ "setExtension": [] })));

    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension on projects --yes")
        .await;

    run.succeeds();
    assert_eq!(
        run.stdout.trim(),
        "projects is already on; nothing changed."
    );
    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension off links")
        .await;
    assert_eq!(run.stdout.trim(), "links is already off; nothing changed.");
    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension off links --json")
        .await;
    assert_eq!(run.json(), json!([]));
}

#[tokio::test]
async fn ext_011_extension_on_for_an_unknown_key_is_not_found_and_sets_nothing() {
    let hub = FakeHub::start().await;
    hub.answer("ExtensionList", data(json!({ "extensions": listed() })));
    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension on nope --yes")
        .await;
    run.exits(3);
    assert_eq!(hub.seen().len(), 1);
}

#[tokio::test]
async fn ext_012_extension_off_shows_the_conflict_with_the_name_and_exits_6() {
    let hub = FakeHub::start().await;
    hub.answer(
        "ExtensionSet",
        refusal(
            "CONFLICT",
            "projects is needed by links; turn links off first",
        ),
    );
    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension off projects")
        .await;
    run.exits(6);
    run.says("needed by links");
    assert_eq!(
        hub.seen()[0].variables,
        json!({ "key": "projects", "on": false })
    );

    let run = hub
        .operator("login-token-for-extension-tests")
        .run("extension off projects --json")
        .await;
    assert_eq!(run.code, 6);
    assert_eq!(run.error()["code"], "CONFLICT");
}
