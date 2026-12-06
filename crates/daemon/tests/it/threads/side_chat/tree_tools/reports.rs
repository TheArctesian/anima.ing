use std::{path::Path, time::Duration};

use agent_threads::control::{Action, Outcome};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{credential, probe_tool};
use crate::threads::{
    git::one_commit,
    side_chat::{FIRST, call, delegated::start_parent, ended, kit, wire},
};

const REPORT: &str = "anima_report_to_parent";

#[tokio::test]
async fn th84_a_report_waits_for_its_exact_completed_child_turn() {
    let mut kit = kit();
    let project = kit.path("work");
    one_commit(&project);
    let mut calls = kit.client().await;
    let mut watch = kit.client().await;
    assert_eq!(call(&mut watch, Action::Watch).await, Outcome::Ok);
    let (parent, parent_folder) = start_parent(&mut calls, project).await;
    ended(&mut watch, parent, FIRST).await;
    let parent_token = credential(&wire(&parent_folder, "thread/start")[0]);

    let Outcome::Started {
        thread: child,
        folder,
    } = call(
        &mut calls,
        Action::StartChild {
            parent,
            request: Uuid::now_v7(),
            brief: "hold the report turn".to_owned(),
        },
    )
    .await
    else {
        panic!("start a child whose provider turn stays open");
    };
    let child_token = credential(&wire(&folder, "thread/start")[0]);
    let report = json!({"found": "The child built the fixture.", "remaining": "The installed app is unverified."});
    assert_eq!(tool(&parent_token, REPORT, &report)["outcome"], "refused");
    let submitted = tool(&child_token, REPORT, &report);
    assert_eq!(submitted["outcome"], "waiting_for_turn", "{submitted:?}");
    assert_eq!(tool(&child_token, REPORT, &report), submitted);
    assert_eq!(
        tool(
            &child_token,
            REPORT,
            &json!({"found": "different", "remaining": "changes"})
        )["outcome"],
        "refused"
    );
    assert!(last(&parent_token, child).is_null());
    std::fs::write(folder.join("settle-report-turn"), "").unwrap();
    ended(&mut watch, child, FIRST).await;
    let ready = wait_for_report(&parent_token, child).await;
    assert_eq!(ready["turn"], submitted["turn"]);
    assert_eq!(ready["turn_outcome"], "completed");
    assert_eq!(ready["untrusted_child_report"]["found"], report["found"]);
    assert_eq!(
        tool(&child_token, "anima_read_child", &json!({"child": child}))["outcome"],
        "refused"
    );
    assert_eq!(
        wire(&parent_folder, "turn/start").len(),
        1,
        "the report does not send a parent prompt"
    );

    kit.end_runner();
    assert_saved(&kit.threads(), child);
}

async fn wait_for_report(token: &Path, child: Uuid) -> Value {
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            let report = last(token, child);
            if !report.is_null() {
                break report;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap()
}

fn assert_saved(folder: &Path, child: Uuid) {
    let record: Value =
        serde_json::from_slice(&std::fs::read(folder.join("threads.json")).unwrap()).unwrap();
    let reports = record["delegated_reports"].as_array().unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0]["child"], child.to_string());
    assert_eq!(reports[0]["outcome"], "completed");
}

fn last(token: &Path, child: Uuid) -> Value {
    tool(token, "anima_read_child", &json!({"child": child}))["last_report"].clone()
}

fn tool(token: &Path, name: &str, arguments: &Value) -> Value {
    let replies = probe_tool(token, name, arguments);
    serde_json::from_str(replies[2]["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}
