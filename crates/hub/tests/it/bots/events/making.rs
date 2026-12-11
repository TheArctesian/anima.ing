//! The bot that the tests of the events make: one bot of the project of `octo/widgets`, with
//! `ASKER` on "Who may ask" (THR-268).

use serde_json::json;

use super::ASKER;
use crate::projects::forge::Forge;

/// A bot of the project of `octo/widgets` that listens to `events`, with `ASKER` on its list.
pub(super) async fn bot_of(forge: &Forge, name: &str, events: &[&str]) -> String {
    let project = forge.kit.project("widgets").await;
    let input = json!({
        "name": name, "program": "codex", "projectId": project["id"],
        "repositoryId": forge.repository, "instructions": "Fix what the event names.",
        "events": events, "workers": 1,
    });
    let made = forge
        .kit
        .post(
            "mutation($input: BotInput!) { makeBot(input: $input) { id revision } }",
            json!({ "input": input }),
        )
        .await;
    let id = made["data"]["makeBot"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no bot: {made}"))
        .to_owned();
    let askers = forge
        .kit
        .post(
            "mutation($id: ID!, $accounts: [ID!]!) { \
             setBotAskers(id: $id, revision: 1, accounts: $accounts) { id } }",
            json!({ "id": id, "accounts": [ASKER.to_string()] }),
        )
        .await;
    assert!(askers["errors"].is_null(), "{askers}");
    id
}
