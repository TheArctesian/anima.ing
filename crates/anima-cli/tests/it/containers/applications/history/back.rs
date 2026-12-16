//! H128. Negotiate only inside the original credential scope.
use super::{API_KEY, APPLICATION, FIRST, FakeHub, LOGIN_TOKEN, cli, data, json, page};

const OPERATOR: &str =
    r#"Unknown argument "includeBack" on field "applicationWork" of type "Query"."#;
const SUMMARY: &str =
    r#"Unknown argument "includeBack" on field "applicationHistorySummary" of type "Query"."#;

#[tokio::test]
async fn h128_cli_shows_back_and_preserves_older_operator_history() {
    let hub = FakeHub::start().await;
    hub.answer(
        "ApplicationHistory",
        page(FIRST, "BACK", ("DONE", None), None),
    );
    let modern = cli(&hub, LOGIN_TOKEN, &[]).await;
    assert_eq!(modern.json()["nodes"][0]["kind"], "BACK");
    let older = FakeHub::start().await;
    older
        .answer(
            "ApplicationHistory",
            json!({"errors":[{"message":OPERATOR}]}),
        )
        .answer(
            "LegacyApplicationHistory",
            page(FIRST, "UPDATE", ("DONE", None), None),
        );
    let answer = cli(&older, LOGIN_TOKEN, &[]).await;
    assert_eq!(answer.json()["nodes"][0]["kind"], "UPDATE");
    let calls = older.seen();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].variables, calls[1].variables);
    assert_eq!(
        calls[1].query,
        calls[0]
            .query
            .replace(", includeBack: true", "")
            .replace("query ApplicationHistory", "query LegacyApplicationHistory")
    );
}

#[tokio::test]
async fn h128_older_hub_cannot_switch_the_agent_to_operator_history() {
    let hub = FakeHub::start().await;
    hub.answer(
        "ApplicationHistorySummary",
        json!({"errors":[{"message":SUMMARY}]}),
    )
    .answer(
        "LegacyApplicationHistorySummary",
        data(json!({"applicationHistorySummary":null})),
    );
    let output = cli(&hub, API_KEY, &["--device", APPLICATION]).await;
    assert_eq!(output.code, 0, "{output:?}");
    let calls = hub.seen();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].variables, calls[1].variables);
    assert_eq!(
        calls[1].query,
        calls[0].query.replace(", includeBack: true", "").replace(
            "query ApplicationHistorySummary",
            "query LegacyApplicationHistorySummary"
        )
    );
    assert!(!calls[1].query.contains("actorName"));
    for response in [
        json!({"errors":[{"message":OPERATOR}]}),
        json!({"errors":[{"message":SUMMARY,"extensions":{"code":"FORBIDDEN"}}]}),
        json!({"errors":[{"message":SUMMARY},{"message":"Refused"}]}),
        json!({"errors":[{"message":SUMMARY}],"data":{"applicationHistorySummary":null}}),
    ] {
        let denied = FakeHub::start().await;
        denied.answer("ApplicationHistorySummary", response);
        let output = cli(&denied, API_KEY, &["--device", APPLICATION]).await;
        assert_ne!(output.code, 0);
        assert_eq!(denied.seen().len(), 1);
    }
}
