//! Agent starts derive their authority from the running root’s credential.

use agent_threads::control::{Action, Outcome};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{credential, probe_tool, write_private};
use crate::threads::{
    git::one_commit,
    side_chat::{FIRST, call, delegated::start_parent, ended, kit, wire},
};

const START: &str = "anima_start_child";

#[tokio::test]
async fn th82_agent_start_has_no_parent_selector_and_replays_one_bound_child() {
    let kit = kit();
    let project = kit.path("work");
    one_commit(&project);
    let mut calls = kit.client().await;
    let mut watch = kit.client().await;
    assert_eq!(call(&mut watch, Action::Watch).await, Outcome::Ok);
    let (one, one_folder) = start_parent(&mut calls, project.clone()).await;
    ended(&mut watch, one, FIRST).await;
    let (two, two_folder) = start_parent(&mut calls, project).await;
    ended(&mut watch, two, FIRST).await;
    let one_credential = credential(&wire(&one_folder, "thread/start")[0]);
    let two_credential = credential(&wire(&two_folder, "thread/start")[0]);
    let request = Uuid::now_v7();
    let brief = "agent child brief only";
    let args = json!({"request": request, "brief": brief});

    let forged = probe_tool(
        &one_credential,
        START,
        &json!({
            "request": request, "brief": brief, "parent": two
        }),
    );
    assert_eq!(forged[2]["error"]["code"], -32602);
    let first = payload(&probe_tool(&one_credential, START, &args));
    assert_eq!(first["outcome"], "started", "{first:?}");
    let child: Uuid = serde_json::from_value(first["thread"].clone()).unwrap();
    let child_folder = std::path::Path::new(first["folder"].as_str().unwrap());
    assert_ne!(child_folder, one_folder);
    assert_ne!(child_folder, two_folder);
    assert_eq!(payload(&probe_tool(&one_credential, START, &args)), first);
    assert_eq!(
        payload(&probe_tool(&two_credential, START, &args))["outcome"],
        "refused"
    );
    assert_eq!(wire(child_folder, "turn/start").len(), 1);
    assert!(
        wire(child_folder, "turn/start")[0]
            .to_string()
            .contains(brief)
    );

    let rows = call(&mut calls, Action::List).await;
    let Outcome::Threads { threads, .. } = rows else {
        panic!("list the agent's child: {rows:?}");
    };
    let scoped: Vec<_> = threads
        .into_iter()
        .filter(|row| row.delegated_from.is_some())
        .collect();
    assert_eq!(scoped.len(), 1);
    assert_eq!(scoped[0].id, child);
    assert_eq!(scoped[0].delegated_from, Some(one));

    let stale = one_credential.with_file_name("copied-start-fixture");
    write_private(&stale, &std::fs::read(&one_credential).unwrap());
    assert!(matches!(
        call(&mut calls, Action::Stop { thread: one }).await,
        Outcome::Stopped { .. }
    ));
    let rejected = probe_tool(
        &stale,
        START,
        &json!({"request": Uuid::now_v7(), "brief": brief}),
    );
    assert_eq!(rejected[2]["result"]["isError"], true);
}

fn payload(replies: &[Value]) -> Value {
    let text = replies[2]["result"]["content"][0]["text"].as_str().unwrap();
    serde_json::from_str(text).unwrap()
}
