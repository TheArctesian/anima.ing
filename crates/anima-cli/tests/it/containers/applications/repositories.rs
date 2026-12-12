//! H86 repository and branch choices across CLI and MCP.

use serde_json::json;

use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, hub};

const REPO: &str = "0190a000-0000-7000-8002-000000000086";
const SHA: &str = "a12d533d5369ed019a41d76ccf0a003f231a4c14";
const TOOL: &str = "anima_application_repositories";

fn seed_repository_choices(hub: &FakeHub) {
    hub.answer("HostingRepositoryChoices", data(json!({
        "projects": {
            "edges": [{ "node": { "repositories": [
                { "id": REPO, "fullName": "test/available", "access": "READY", "gone": false, "leftOut": false },
                { "id": "gone", "fullName": "test/old", "access": "READY", "gone": true, "leftOut": false },
                { "id": "paused", "fullName": "test/held", "access": "PAUSED", "gone": false, "leftOut": false }
            ] } }],
            "pageInfo": { "hasNextPage": true, "endCursor": "next-project-page" }
        }
    })));
    hub.answer(
        "HostingRepositoryBranches",
        data(json!({
            "branches": {
                "edges": [{ "node": { "name": "main", "sha": SHA } }],
                "pageInfo": { "hasNextPage": false, "endCursor": null },
                "read": { "at": "2026-12-11T20:00:00Z", "stale": false }
            }
        })),
    );
}

#[tokio::test]
async fn h86_agent_and_cli_share_ready_choices_and_exact_branch_evidence() {
    let hub = hub().await;
    seed_repository_choices(&hub);
    let desk = Desk::new();
    let (exit, listing, err) = desk
        .run(
            API_KEY,
            &[
                "application",
                "repositories",
                "--json",
                "--hub",
                &hub.origin,
            ],
        )
        .await;
    assert_eq!(exit, 0, "{err}");
    let choices = serde_json::from_str::<serde_json::Value>(&listing).unwrap();
    assert_eq!(
        choices,
        json!({
            "repositories": [{ "id": REPO, "fullName": "test/available" }],
            "nextCursor": "next-project-page"
        })
    );

    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let mcp = session.call(TOOL, json!({})).await;
    assert_eq!(mcp["structuredContent"]["choices"], choices);
    let mcp = session.call(TOOL, json!({ "repository": REPO })).await;
    let page = &mcp["structuredContent"]["branchPage"];
    assert_eq!(page["repositoryId"], REPO);
    assert_eq!(page["branches"][0], json!({ "name": "main", "sha": SHA }));
    assert_eq!(page["read"]["stale"], false);
    let bad = session
        .call(
            TOOL,
            json!({ "repository": "test/available", "file": "compose.yaml" }),
        )
        .await;
    assert_eq!(bad["isError"], true);
    session.finish().await;
    let operations: Vec<_> = hub.seen().into_iter().map(|read| read.operation).collect();
    assert_eq!(
        operations,
        [
            "HostingRepositoryChoices",
            "Me",
            "KeyPermissions",
            "HostingRepositoryChoices",
            "HostingRepositoryBranches"
        ]
    );
}
