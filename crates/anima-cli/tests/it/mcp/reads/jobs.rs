//! A2j. Follow a job without requesting logs, repository or other job inputs.
use super::{API_KEY, Desk, Value, data, hub, json, structured};
use crate::kit::Anima;
const ID: &str = "0190a000-0000-7000-8002-000000000001";
const TOOL: &str = "anima_job_get";

fn row(state: &str) -> Value {
    json!({"job":{"id":ID,"attempt":1,"state":state}})
}

fn reply(state: &str) -> Value {
    let mut status = row(state);
    status["log"] = json!("raw-log-sentinel");
    status["job"]["repository"] = json!("source-sentinel");
    data(json!({"job":status}))
}

#[tokio::test]
async fn a2j_cli_and_mcp_follow_only_the_selected_job_status() {
    let hub = hub().await;
    hub.answer("JobProgress", reply("RUNNING"))
        .answer("JobProgress", reply("DONE"))
        .answer("JobProgress", reply("FINISHING"))
        .answer("JobProgress", reply("DONE"));
    let result = Anima::new()
        .with("ANIMA_HUB", &hub.origin)
        .with("ANIMA_TOKEN", API_KEY)
        .run(&["job", "get", ID, "--checks", "3", "--json"])
        .await;
    assert_eq!(result.code, 0, "{result:?}");
    assert_eq!(result.json(), row("DONE"));
    let (mut session, _) = Desk::new()
        .start(&hub, API_KEY, &["--read-only", "--toolsets", "projects"])
        .await;
    let answer = session.call(TOOL, json!({"id": ID, "checks": 3})).await;
    assert_eq!(structured(&answer)["job"], result.json());
    assert!(!answer.to_string().contains("sentinel"));
    let seen = hub.seen();
    let reads: Vec<_> = seen
        .iter()
        .filter(|r| r.operation == "JobProgress")
        .collect();
    assert_eq!(reads.len(), 4);
    assert!(reads.iter().all(|r| r.variables == json!({"id":ID})));
    assert!(!seen.iter().any(|r| r.operation == "JobDetail"));
    session.finish().await;
}

#[tokio::test]
async fn a2j_cannot_downgrade_invalid_checks_to_a_log_read() {
    let hub = hub().await;
    let (mut session, _) = Desk::new()
        .start(&hub, API_KEY, &["--read-only", "--toolsets", "projects"])
        .await;
    let before = hub.seen().len();
    for count in [Value::Null, json!(0), json!(21), json!("2")] {
        let answer = session.call(TOOL, json!({"id": ID, "checks": count})).await;
        assert_eq!(answer["isError"], true, "{answer}");
    }
    assert_eq!(hub.seen().len(), before);
    hub.answer("JobDetail", data(json!({"job":null})));
    let answer = session.call(TOOL, json!({"id":ID})).await;
    assert_eq!(structured(&answer)["job"], Value::Null);
    assert_eq!(hub.seen().last().unwrap().operation, "JobDetail");
    session.finish().await;
}

#[tokio::test]
async fn a2j_no_stale_state_on_loss_or_job_substitution() {
    let hub = hub().await;
    let cli = Anima::new()
        .with("ANIMA_HUB", &hub.origin)
        .with("ANIMA_TOKEN", API_KEY);
    let mut changed = row("DONE");
    changed["job"]["id"] = json!("0190a000-0000-7000-8002-000000000002");
    for replacement in [Value::Null, changed, row("UNKNOWN-SENTINEL")] {
        hub.answer("JobProgress", reply("CLAIMED"))
            .answer("JobProgress", data(json!({"job":replacement})));
    }
    for _ in 0..3 {
        let result = cli
            .run(&["job", "get", ID, "--checks", "2", "--json"])
            .await;
        assert_ne!(result.code, 0);
        result.assert_never_shows("CLAIMED");
        result.assert_never_shows("UNKNOWN-SENTINEL");
        assert!(
            result.stderr.contains("confirm current job status"),
            "{result:?}"
        );
    }
}
