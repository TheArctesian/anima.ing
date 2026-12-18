use super::{FakeHub, REPOSITORY, SHA, ask, data, json, project, variables};

#[tokio::test]
async fn workspace_cli_requests_only_selected_reports() {
    let hub = FakeHub::start().await;
    project(&hub);
    let read = json!({"at":"2026-12-16T00:00:00Z","stale":false,"problem":null});
    hub.answer("CommitReport",data(json!({"commits":{"activity":{"days":[],"partial":false},"read":read,"edges":[{"node":{"sha":SHA,"parents":[],"diff":null}}]}})));
    let result = ask(
        &hub,
        &["repo", "commits", REPOSITORY, "--activity", "--json"],
    )
    .await;
    assert_eq!(result.code, 0, "{result:?}");
    assert_eq!(result.json()["activity"]["partial"], false);
    let result = ask(
        &hub,
        &[
            "repo", "commits", REPOSITORY, "--diff", "--ref", SHA, "--json",
        ],
    )
    .await;
    assert_eq!(result.code, 0, "{result:?}");
    let sent = variables(&hub, "CommitReport");
    assert_eq!(sent[0]["diff"], false);
    assert_eq!(sent[1]["diff"], true);
    assert_eq!(sent[1]["ref"], SHA);
    hub.answer("EventTimeline", data(json!({"events":{"timeline":[]}})));
    let until = "2026-12-16T00:00:00Z";
    let result = ask(
        &hub,
        &[
            "event",
            "list",
            "--timeline",
            "--until",
            until,
            "--source",
            "device",
            "--json",
        ],
    )
    .await;
    assert_eq!(result.code, 0, "{result:?}");
    let filter = &variables(&hub, "EventTimeline")[0]["filter"];
    assert_eq!(filter["until"], until);
    assert_eq!(filter["source"], json!(["DEVICE"]));
}
