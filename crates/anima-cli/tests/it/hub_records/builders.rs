//! BLD-023, BLD-025, CMD-014, CMD-024.

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};

const TOKEN: &str = "login-token-for-builder-tests";
const BUILDER_TOKEN: &str = "builder-token-6d2e8f0a1b3c4d5e";
const ID: &str = "0190a000-0000-7000-9001-000000000001";

fn builder() -> Value {
    json!({
        "id": ID, "name": "mac-mini", "platform": { "os": "MACOS", "arch": "AARCH64" },
        "clientAddr": "100.64.0.20", "enrolledAt": "2026-11-01T09:00:00+00:00",
        "lastSeenAt": null, "online": false,
    })
}

#[tokio::test]
async fn builder_list_prints_a_table_and_json() {
    let hub = FakeHub::start().await;
    hub.answer("BuilderList", data(json!({ "builders": [builder()] })));
    let run = hub.operator(TOKEN).run("builder list").await;
    run.succeeds();
    let row = run.stdout.lines().nth(1).expect("a row");
    assert!(
        row.starts_with("mac-mini") && row.contains("MACOS AARCH64"),
        "{row}"
    );
    let run = hub.operator(TOKEN).run("builder list --json").await;
    assert_eq!(run.json()[0]["clientAddr"], "100.64.0.20");
}

#[tokio::test]
async fn bld_023_enrol_prints_the_token_once_on_stdout_with_a_note_on_stderr() {
    let hub = FakeHub::start().await;
    let enrolment = json!({
        "builder": builder(), "token": BUILDER_TOKEN, "expiresAt": "2027-11-01T09:00:00+00:00",
    });
    hub.answer("BuilderEnrol", data(json!({ "enrolBuilder": enrolment })));
    let run = hub
        .operator(TOKEN)
        .run("builder enrol --name mac-mini --os macos --arch aarch64")
        .await;
    run.succeeds();
    assert_eq!(run.stdout, format!("{BUILDER_TOKEN}\n"));
    run.says("shown one time");
    assert!(!run.stderr.contains(BUILDER_TOKEN), "{}", run.stderr);
    let seen = hub.seen();
    assert_eq!(
        seen[0].variables["platform"],
        json!({ "os": "MACOS", "arch": "AARCH64" })
    );
}

#[tokio::test]
async fn cmd_014_enrol_to_file_keeps_the_token_off_stdout_and_stderr() {
    let hub = FakeHub::start().await;
    let enrolment = json!({
        "builder": builder(), "token": BUILDER_TOKEN, "expiresAt": "2027-11-01T09:00:00+00:00",
    });
    hub.answer("BuilderEnrol", data(json!({ "enrolBuilder": enrolment })));
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("builder.token");
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "builder enrol --name mac-mini --os macos --arch aarch64 --to-file {} --json",
            path.display()
        ))
        .await;
    run.succeeds();
    run.assert_never_shows(BUILDER_TOKEN);
    assert_eq!(
        std::fs::read_to_string(&path).expect("a file"),
        BUILDER_TOKEN
    );
}

#[tokio::test]
async fn cmd_024_revoke_by_name_needs_yes_and_then_deletes_by_id() {
    let hub = FakeHub::start().await;
    hub.answer("BuilderList", data(json!({ "builders": [builder()] })))
        .answer("BuilderRevoke", data(json!({ "revokeBuilder": ID })));
    let refused = hub.operator(TOKEN).run("builder revoke mac-mini").await;
    refused.exits(2);
    refused.says("--yes");
    assert!(
        hub.seen()
            .iter()
            .all(|seen| seen.operation != "BuilderRevoke")
    );

    let run = hub
        .operator(TOKEN)
        .run("builder revoke mac-mini --yes")
        .await;
    run.succeeds();
    let seen = hub.seen();
    let revoke = seen
        .iter()
        .find(|s| s.operation == "BuilderRevoke")
        .expect("a call");
    assert_eq!(revoke.variables["id"], ID);
}

#[tokio::test]
async fn builder_revoke_of_an_unknown_builder_exits_3_and_a_forbidden_enrol_exits_5() {
    let hub = FakeHub::start().await;
    hub.answer("BuilderList", data(json!({ "builders": [] })));
    let run = hub.operator(TOKEN).run("builder revoke ghost --yes").await;
    run.exits(3);

    let hub = FakeHub::start().await;
    hub.answer(
        "BuilderEnrol",
        refusal("FORBIDDEN", "Login or browser token only."),
    );
    let run = hub
        .operator(TOKEN)
        .run("builder enrol --name x --os linux --arch x86-64")
        .await;
    run.exits(5);
    assert_eq!(run.stdout, "");
}

#[tokio::test]
async fn cmd_024_c10_revoke_by_id_does_not_list_the_builders_first() {
    let hub = FakeHub::start().await;
    hub.answer("BuilderRevoke", data(json!({ "revokeBuilder": ID })));
    let run = hub
        .operator(TOKEN)
        .run(&format!("builder revoke {ID} --yes"))
        .await;
    run.succeeds();
    let operations: Vec<String> = hub.seen().into_iter().map(|seen| seen.operation).collect();
    assert_eq!(operations, ["BuilderRevoke"]);
}
