//! H100: only the exact job and matching load are read after the existing keep request.

use super::{ADDRESS, COPY, MACHINE, OTHER_COPY, OTHER_MACHINE, anima, listed};
use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{Desk, LOGIN_TOKEN, hub};
use graphql_parser::{parse_query, query};
use serde_json::{Value, json};

const JOB: &str = "0190a000-0000-7000-8009-000000000004";
const READ_AT: &str = "2026-12-11T18:25:00Z";

fn answers(hub: &FakeHub, device: &str) {
    hub.answer("ModelCopies", data(json!({ "modelCopies": listed() })));
    hub.answer("ModelCopyKeep", data(json!({ "keepModelCopy": JOB })));
    hub.answer(
        "ModelMemoryPolicy",
        data(json!({ "modelCopies": [
            { "id": OTHER_COPY, "address": ADDRESS, "place": { "kind": "MACHINE", "id": OTHER_MACHINE }, "load": null },
            { "id": COPY, "address": ADDRESS, "place": { "kind": "MACHINE", "id": MACHINE },
              "load": { "state": "READY", "pinned": false, "idleSeconds": 900, "readAt": READ_AT } }
        ] })),
    );
    hub.answer(
        "ModelKeepJob",
        data(json!({ "job": {
            "log": "synthetic-log-canary",
            "job": { "id": JOB, "kind": "model", "type": "model_keep", "deviceId": device,
                "state": "FAILED", "reason": "limit_disk", "createdAt": READ_AT,
                "changedAt": "2026-12-11T18:30:00Z", "endedAt": "2026-12-11T18:30:00Z" }
        } })),
    );
}

fn assert_job_query(query: &str) {
    let parsed = parse_query::<String>(query).expect("GraphQL");
    let operation = parsed
        .definitions
        .iter()
        .find_map(|definition| match definition {
            query::Definition::Operation(query::OperationDefinition::Query(operation))
                if operation.name.as_deref() == Some("ModelKeepJob") =>
            {
                Some(operation)
            }
            _ => None,
        })
        .expect("ModelKeepJob operation");
    let [query::Selection::Field(root)] = operation.selection_set.items.as_slice() else {
        panic!("only the job root");
    };
    assert_eq!(&root.name, "job");
    assert_eq!(
        root.arguments,
        [("id".to_owned(), query::Value::Variable("id".to_owned()))]
    );
    let [query::Selection::Field(summary)] = root.selection_set.items.as_slice() else {
        panic!("only the job summary, without log");
    };
    assert_eq!(&summary.name, "job");
    assert_eq!(summary.selection_set.items.len(), 9);
}

#[tokio::test]
async fn h100_cli_keeps_failed_job_requested_pin_and_observed_load_independent() {
    let hub = hub().await;
    answers(&hub, MACHINE);
    let result = anima(
        &hub,
        &[
            "model",
            "pin",
            MACHINE,
            ADDRESS,
            "--idle-seconds",
            "60",
            "--status",
        ],
    )
    .await;
    assert_eq!(result.code, 0, "{result:?}");
    assert!(!result.stdout.contains("synthetic-log-canary"));
    let receipt = result.json();
    assert_eq!(receipt["job"], JOB);
    assert_eq!(receipt["copyId"], COPY);
    assert_eq!(receipt["requestedIdleSeconds"], 60);
    assert_eq!(receipt["requestedPinned"], true);
    let observed = &receipt["observation"];
    assert_eq!(observed["jobStatus"]["state"], "FAILED");
    assert_eq!(observed["jobStatus"]["reason"], "limit_disk");
    assert_eq!(
        observed["memory"]["observedLoad"],
        json!({
            "state": "READY", "pinned": false, "idleSeconds": 900, "readAt": READ_AT
        })
    );
    assert_eq!(observed["memory"]["persistedPolicy"], Value::Null);
    let sent = hub.seen();
    let detail = sent
        .iter()
        .find(|r| r.operation == "ModelKeepJob")
        .expect("read receipt");
    assert_eq!(detail.variables, json!({ "id": JOB }));
    assert_job_query(&detail.query);
    let queue = sent
        .iter()
        .find(|r| r.operation == "ModelCopyKeep")
        .expect("queue");
    assert_eq!(
        queue.variables,
        json!({ "id": COPY, "keep": { "pinned": true, "idleSeconds": 60 } })
    );
}

#[tokio::test]
async fn h100_stdio_keeps_original_queue_shape_and_rejects_wrong_machine_job_evidence() {
    let hub = hub().await;
    hub.answer("ModelCopies", data(json!({ "modelCopies": listed() })));
    hub.answer("ModelCopyKeep", data(json!({ "keepModelCopy": JOB })));
    answers(&hub, OTHER_MACHINE);
    let (mut session, _) = Desk::new()
        .start(&hub, LOGIN_TOKEN, &["--allow-write"])
        .await;
    let args =
        json!({ "device": MACHINE, "model": ADDRESS, "pinned": false, "idleSeconds": 86400 });
    let default = session.call("anima_model_keep", args.clone()).await;
    assert_eq!(default["structuredContent"], json!({ "job": JOB }));
    assert!(hub.seen().iter().all(|r| r.operation != "ModelKeepJob"));
    let mut detailed = args;
    detailed["status"] = Value::Bool(true);
    let result = session.call("anima_model_keep", detailed).await;
    assert_eq!(result["isError"], false, "{result}");
    let receipt = &result["structuredContent"];
    assert_eq!(receipt["copyId"], COPY);
    assert_eq!(receipt["requestedPinned"], false);
    assert_eq!(receipt["requestedIdleSeconds"], 86400);
    assert_eq!(receipt["observation"]["jobStatus"], Value::Null);
    assert_eq!(receipt["observation"]["memory"]["deviceId"], MACHINE);
    session.finish().await;
}

#[tokio::test]
async fn h100_cli_and_mcp_require_exact_identity_before_mutating_an_ambiguous_address() {
    let hub = hub().await;
    let mut choices = listed();
    choices[1]["place"] = choices[0]["place"].clone();
    choices[1]["origin"] = json!("FOUND");
    hub.answer("ModelCopies", data(json!({ "modelCopies": choices })));
    hub.answer("ModelCopyKeep", data(json!({ "keepModelCopy": JOB })));
    let cli = anima(&hub, &["model", "pin", MACHINE, ADDRESS]).await;
    assert_eq!(cli.code, 6, "{cli:?}");
    let (mut session, _) = Desk::new()
        .start(&hub, LOGIN_TOKEN, &["--allow-write"])
        .await;
    let args = json!({ "device": MACHINE, "model": ADDRESS, "pinned": true });
    let refused = session.call("anima_model_keep", args.clone()).await;
    assert_eq!(refused["isError"], true, "{refused}");
    assert!(hub.seen().iter().all(|r| r.operation != "ModelCopyKeep"));

    let cli = anima(
        &hub,
        &["model", "pin", MACHINE, ADDRESS, "--copy-id", OTHER_COPY],
    )
    .await;
    assert_eq!(cli.code, 0, "{cli:?}");
    assert_eq!(cli.json(), JOB);
    let mut exact = args;
    exact["copyId"] = json!(COPY);
    let accepted = session.call("anima_model_keep", exact).await;
    assert_eq!(accepted["structuredContent"], json!({ "job": JOB }));
    let targeted: Vec<_> = hub
        .seen()
        .into_iter()
        .filter(|r| r.operation == "ModelCopyKeep")
        .map(|r| r.variables["id"].clone())
        .collect();
    assert_eq!(targeted, [json!(OTHER_COPY), json!(COPY)]);
    session.finish().await;
}
