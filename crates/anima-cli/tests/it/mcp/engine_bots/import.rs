//! THR-292, TH222, MCP-006: `anima_bot_import_preview` reads a repository or a link through the
//! hub, and takes no file text.

use serde_json::json;

use super::super::engine::{sent, structured};
use super::super::session::{Desk, LOGIN_TOKEN, hub};
use super::REPOSITORY;
use crate::kit::fake_hub::data;

#[tokio::test]
async fn th222_the_preview_tool_sends_a_repository_and_returns_the_drafts() {
    let hub = hub().await;
    hub.answer(
        "BotImportPreview",
        data(json!({ "botImportPreview": {
            "drafts": [{ "origin": ".github/workflows/fix.yml", "name": "fix",
                         "program": "claude_code", "instructions": "Fix the tests.",
                         "schedule": null, "events": ["MENTION"],
                         "leftOut": ["secrets.ANTHROPIC_API_KEY"] }],
            "skipped": [],
        } })),
    );
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let answer = session
        .call(
            "anima_bot_import_preview",
            json!({ "source": "GITHUB_WORKFLOW", "repositoryId": REPOSITORY }),
        )
        .await;
    let result = structured(&answer);
    assert_eq!(result["drafts"][0]["name"], "fix");
    assert_eq!(
        result["drafts"][0]["leftOut"][0],
        "secrets.ANTHROPIC_API_KEY"
    );
    let input = &sent(&hub, "BotImportPreview")[0]["input"];
    assert_eq!(input["source"], "GITHUB_WORKFLOW");
    assert_eq!(input["repositoryId"], REPOSITORY);
    assert_eq!(input["files"], json!([]));
    session.finish().await;
}

#[tokio::test]
async fn th222_the_preview_tool_takes_no_file_text_and_one_place_only() {
    let hub = hub().await;
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let link = "https://github.com/octo/tools/tree/main/.claude/agents";
    for arguments in [
        json!({ "source": "ANIMA", "files": [{ "path": "a.json", "text": "{}" }] }),
        json!({ "source": "ORCA", "repositoryId": REPOSITORY, "link": link }),
        json!({ "source": "ORCA" }),
    ] {
        let answer = session
            .call("anima_bot_import_preview", arguments.clone())
            .await;
        assert_eq!(answer["isError"], true, "{arguments}: {answer}");
    }
    assert_eq!(
        sent(&hub, "BotImportPreview"),
        Vec::<serde_json::Value>::new()
    );
    session.finish().await;
}
