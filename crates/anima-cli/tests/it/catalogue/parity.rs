//! Catalogue filtering and metadata through the CLI and MCP read entry points.
use serde_json::{Value, json};

use super::{COMPOSE, DIGEST, GENERATED_REASON, anima, generated, listed};
use crate::kit::fake_hub::data;
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

fn ids(entries: &Value) -> Vec<&str> {
    entries
        .as_array()
        .expect("recipe list")
        .iter()
        .map(|entry| entry["id"].as_str().expect("recipe id"))
        .collect()
}

#[tokio::test]
async fn h72_catalogue_filters_and_metadata_agree_across_cli_and_mcp() {
    let hub = hub().await;
    hub.answer("CatalogueList", data(listed()));
    let cases: [(&[&str], Value, &[&str]); 4] = [
        (
            &["--query", " RECORDER "],
            json!({"query":" RECORDER "}),
            &["owntracks-recorder"],
        ),
        (
            &["--tier", "tested"],
            json!({"tier":"TESTED"}),
            &["owntracks-recorder", "postgresql"],
        ),
        (
            &["--class", "shell"],
            json!({"class":"SHELL"}),
            &["code-server"],
        ),
        (
            &["--class", "application", "--tag", " LINUXSERVER "],
            json!({"class":"APPLICATION","tag":" LINUXSERVER "}),
            &["jellyfin"],
        ),
    ];
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    for (filters, arguments, expected) in cases {
        let mut command = vec!["catalogue", "list", "--json"];
        command.extend_from_slice(filters);
        let run = anima(&hub, &command).await;
        assert_eq!(run.code, 0, "{run:?}");
        let entries = run.json();
        assert_eq!(ids(&entries), expected);
        let reply = session.call("anima_catalogue_list", arguments).await;
        assert_eq!(reply["isError"], false, "{reply}");
        assert_eq!(reply["structuredContent"]["count"], expected.len());
        assert_eq!(reply["structuredContent"]["entries"], entries);
        if expected == ["jellyfin"] {
            let entry = &entries[0];
            assert_eq!(entry["version"], "10.11.3");
            assert_eq!(entry["digests"], json!([DIGEST]));
            assert_eq!(entry["marks"], json!(["NETWORK_PORT"]));
            assert_eq!(entry["networkPorts"][0]["port"], 7359);
            assert_eq!(entry["install"]["needsOpenToNetwork"], true);
            assert_eq!(entry["install"]["reason"], GENERATED_REASON);
            assert_eq!(entry["install"]["refusal"], "GENERATED_NOT_TESTED");
            assert!(entry["lastMachineTest"].is_null());
        }
    }
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    assert!(hub.seen().iter().all(|seen| matches!(
        seen.operation.as_str(),
        "Me" | "KeyPermissions" | "CatalogueList"
    )));
}

#[tokio::test]
async fn h72_catalogue_show_keeps_recipe_details_and_transport_boundaries() {
    let hub = hub().await;
    hub.answer("CatalogueShow", data(generated()));
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let shown = anima(&hub, &["catalogue", "show", "jellyfin", "--json"]).await;
    assert_eq!(shown.code, 0, "{shown:?}");
    let mut details = shown.json();
    let compose = details
        .as_object_mut()
        .expect("recipe detail")
        .remove("composeFile")
        .expect("CLI Compose file");
    assert_eq!(compose, COMPOSE);
    let reply = session
        .call("anima_catalogue_show", json!({"id":"jellyfin"}))
        .await;
    assert_eq!(reply["isError"], false, "{reply}");
    assert_eq!(reply["structuredContent"]["entry"], details);
    // MCP-008 preserves the Compose lines and normalizes the final line break.
    assert_eq!(
        reply["structuredContent"]["composeFile"],
        COMPOSE.trim_end_matches('\n')
    );
    assert_eq!(details["id"], "jellyfin");
    assert_eq!(details["digests"], json!([DIGEST]));
    assert_eq!(details["streams"][0]["port"], 7359);
    assert_eq!(details["optionalParts"][0]["needsMachineSetting"], true);
    assert_eq!(details["install"]["reason"], GENERATED_REASON);

    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    for seen in hub.seen() {
        match seen.operation.as_str() {
            "Me" | "KeyPermissions" => {}
            "CatalogueShow" => assert_eq!(seen.variables, json!({"id":"jellyfin"})),
            unexpected => panic!("Unexpected operation {unexpected}"),
        }
    }
}
