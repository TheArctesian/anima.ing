use serde_json::json;

use super::{SERVER, answers, follows, server};
use crate::mcp::session::{API_KEY, Desk, hub_holding};

const TOOLS: [&str; 6] = [
    "anima_cloud_accounts",
    "anima_cloud_account_options",
    "anima_cloud_servers",
    "anima_cloud_server_create",
    "anima_cloud_server_delete",
    "anima_cloud_found_servers",
];
const SET: [&str; 2] = ["--toolsets", "cloud"];

#[tokio::test]
async fn cvm_030_an_agent_makes_follows_and_deletes_a_server() {
    let hub = hub_holding(json!(["CLOUD_SERVERS"])).await;
    answers(&hub);
    follows(&hub, &server("JOINED", None));
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &SET).await;
    let names = session.tool_names().await;
    for name in TOOLS {
        assert!(names.iter().any(|one| one == name), "{names:?}");
    }
    let places = session.call(TOOLS[1], json!({ "account": "Work" })).await;
    assert_eq!(places["structuredContent"]["types"], json!([]), "{places}");
    let order = json!({ "account": "Work", "name": "web-1", "location": "fsn1",
                        "image": "ubuntu-24.04", "type": "cx23", "idleMinutes": 90 });
    let made = session.call(TOOLS[3], order).await;
    assert_eq!(
        made["structuredContent"]["server"]["state"], "CREATING",
        "{made}"
    );
    assert_eq!(
        hub.sent("CloudServerCreate")["input"]["end"]["idleMinutes"],
        90
    );
    let followed = session.call(TOOLS[2], json!({})).await;
    assert_eq!(
        followed["structuredContent"]["servers"][0]["state"],
        "JOINED"
    );

    let wrong = json!({ "server": "web-1", "confirm": "" });
    let refused = session.call(TOOLS[4], wrong).await;
    assert_eq!(refused["isError"], true, "{refused}");
    assert!(!hub.operations().contains(&"CloudServerDelete".to_owned()));
    let right = json!({ "server": "web-1", "confirm": "web-1" });
    let gone = session.call(TOOLS[4], right).await;
    assert_eq!(gone["structuredContent"]["deleted"], SERVER, "{gone}");
    session.finish().await;
}

#[tokio::test]
async fn cvm_030_no_tool_is_listed_without_the_permission_or_the_set() {
    let without = hub_holding(json!([])).await;
    let holding = hub_holding(json!(["CLOUD_SERVERS"])).await;
    for (hub, args) in [(&without, &SET[..]), (&holding, &[])] {
        let desk = Desk::new();
        desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
        let (mut session, _) = desk.start(hub, API_KEY, args).await;
        let names = session.tool_names().await;
        assert!(
            !names.iter().any(|one| TOOLS.contains(&&**one)),
            "{names:?}"
        );
        session.finish().await;
    }
}

#[tokio::test]
async fn mcp_004_no_cloud_tool_takes_a_credential_or_gives_an_install_code() {
    let hub = hub_holding(json!(["CLOUD_SERVERS"])).await;
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &SET).await;
    let names = session.tool_names().await;
    assert!(
        !(names.iter()).any(|name| name.contains("connect") || name.contains("import")),
        "{names:?}"
    );
    session.finish().await;
}
