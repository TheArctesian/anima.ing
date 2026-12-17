//! H160 bounded tracking of direct and repository Compose applies.
use super::{API_KEY, Desk, FakeHub, Value, data, hub, json, request};
use crate::containers::TOKEN;
use crate::kit::Anima;
use crate::kit::fake_hub::refusal;

const TOOL: &str = "anima_application_apply_status";
const OP: &str = "ApplicationApplyStatus";
const ID: &str = "0190a000-0000-7000-8008-000000000001";

fn receipt(state: &str) -> Value {
    let mut row = request();
    row["state"] = json!(state);
    row
}

fn answer(hub: &FakeHub, row: &Value) {
    hub.answer(OP, data(json!({"applicationApply":row})));
}

fn reads(hub: &FakeHub, count: usize) {
    let mut actual = 0;
    for read in hub.seen() {
        match read.operation.as_str() {
            "Me" | "KeyPermissions" => {}
            OP => {
                actual += 1;
                assert_eq!(read.variables, json!({"id":ID}));
                assert!(!read.query.contains("mutation"));
            }
            other => panic!("unexpected operation {other}"),
        }
    }
    assert_eq!(actual, count);
}

async fn cli(hub: &FakeHub, checks: &str) -> crate::kit::Outcome {
    Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&[
            "containers",
            "apply-status",
            ID,
            "--checks",
            checks,
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await
}

#[tokio::test]
async fn h160_pending_cli_read_resumes_in_mcp_and_stops_at_done_even_if_unhealthy() {
    let hub = hub().await;
    let running = receipt("running");
    let mut done = receipt("done");
    done["health"] = json!("unhealthy");
    for row in [
        receipt("queued"),
        running.clone(),
        receipt("finishing"),
        done.clone(),
    ] {
        answer(&hub, &row);
    }
    let run = cli(&hub, "2").await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json(), running);
    reads(&hub, 2);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let result = session.call(TOOL, json!({"id":ID,"checks":20})).await;
    assert_eq!(result["structuredContent"], json!({"apply":done}));
    session.finish().await;
    reads(&hub, 4);
}

#[tokio::test]
async fn h160_default_is_one_read_and_unknown_or_ended_states_do_not_loop() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let pending = receipt("preparing");
    answer(&hub, &pending);
    let mut failed = receipt("failed");
    failed["reason"] = json!("secret_failed");
    answer(&hub, &failed);
    answer(&hub, &receipt("stopped"));
    answer(&hub, &receipt("future_state"));
    let result = session.call(TOOL, json!({"id":ID})).await;
    assert_eq!(result["structuredContent"], json!({"apply":pending}));
    reads(&hub, 1);
    session.finish().await;
    for row in [failed, receipt("stopped"), receipt("future_state")] {
        let run = cli(&hub, "3").await;
        assert_eq!(run.code, 0, "{run:?}");
        assert_eq!(run.json(), row);
    }
    reads(&hub, 4);
}

#[tokio::test]
async fn h160_changed_binding_or_lost_access_never_returns_a_cached_result() {
    let hub = hub().await;
    for field in ["applicationId", "deviceId"] {
        answer(&hub, &receipt("claimed"));
        let mut changed = receipt("done");
        changed[field] = json!("0190a000-0000-7000-8008-000000000091");
        answer(&hub, &changed);
    }
    answer(&hub, &receipt("running"));
    hub.answer(OP, refusal("FORBIDDEN", "Untrusted refusal."));
    answer(&hub, &receipt("running"));
    hub.answer(
        OP,
        refusal("CONFLICT", &format!("{}Untrusted suffix.", "x".repeat(512))),
    );
    let run = cli(&hub, "3").await;
    assert_ne!(run.code, 0);
    assert!(!run.stdout.contains("claimed"));
    reads(&hub, 2);

    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    for (expected, reason) in [
        (4, "Cannot confirm the same application"),
        (6, "do not retry"),
        (8, "read the current state again"),
    ] {
        let result = session.call(TOOL, json!({"id":ID,"checks":3})).await;
        assert_eq!(result["isError"], true, "{result}");
        assert!(result["structuredContent"].is_null());
        let message = result["content"][0]["text"].as_str().unwrap();
        assert!(message.contains(reason), "{message}");
        assert!(!message.contains("Untrusted"));
        reads(&hub, expected);
    }
    session.finish().await;
}

#[tokio::test]
async fn h160_status_check_limits_apply_only_to_compose_tracking() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let list = session.request("tools/list", json!({})).await;
    let fields = |name: &str| {
        let entry = list["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == name)
            .unwrap();
        &entry["inputSchema"]["properties"]
    };
    assert!(fields(TOOL)["checks"].is_object());
    assert!(
        fields("anima_application_back_status")
            .get("checks")
            .is_none()
    );
    for checks in [0, 21] {
        assert_ne!(cli(&hub, &checks.to_string()).await.code, 0);
        let result = session.call(TOOL, json!({"id":ID,"checks":checks})).await;
        assert_eq!(result["isError"], true, "{result}");
        assert!(
            result["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("Choose 1 to 20 checks")
        );
    }
    session.finish().await;
    reads(&hub, 0);
}
