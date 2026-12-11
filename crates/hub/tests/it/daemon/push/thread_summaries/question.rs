//! The open question of a thread on its summary (TH185): read from the `asked` entries that a
//! device uploaded, and gone once a later entry closes the request.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::summaries;
use crate::daemon::{
    batches::time,
    harness::{Daemons, PERMITTED, PVE_01, pushing_now},
};

const QUESTION: &str = "6d1c3f0e-8a42-4b6e-9a43-2d0f6c1b7e55";
const APPROVAL: &str = "9b0f5a3c-2e1d-4c7b-8f6a-1d2e3f4a5b6c";
const LIST: &str = "{ agentThreads { nodes { id state question { request text choices } } } }";

fn asked(request: &str, kind: &str, text: &str, choices: &[&str]) -> Value {
    json!({
        "change": "asked",
        "request": request,
        "detail": {
            "id": "toolu_1", "kind": kind, "tool": "AskUserQuestion", "subject": text,
            "diff": null, "session_rules": [],
            "questions": [{ "key": text, "header": null, "text": text, "choices": choices, "many": false }],
        },
    })
}

async fn upload(hub: &Daemons, token: &str, summary: &Value, entries: &[(i64, Value)]) -> String {
    let entries: Vec<Value> = entries
        .iter()
        .map(|(sequence, content)| json!({ "sequence": sequence, "content": content }))
        .collect();
    let body = json!({ "device": PVE_01, "summary": summary, "entries": entries });
    let request = Request::post("/daemon/v1/threads/entries")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::from(body.to_string()))
        .unwrap();
    let (status, body) = hub.send(request, PERMITTED).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str::<Value>(&body).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn listed_question(hub: &Daemons) -> Value {
    let page = hub.operate(LIST, json!({})).await;
    page["data"]["agentThreads"]["nodes"][0]["question"].clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th185_a_thread_that_needs_you_names_its_open_question_until_the_request_closes(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let hub = Daemons::at(&pool, now).await;
    let token = hub.token_for(PVE_01).await;
    let summary = summaries(&time(now), 1, 1, "Login fix")["summaries"][0].clone();
    let question = asked(
        QUESTION,
        "question",
        "Push fix/812-login?",
        &["Push only", "Push and mark ready"],
    );
    let approval = asked(APPROVAL, "command", "git push", &[]);
    let id = upload(&hub, &token, &summary, &[(1, question), (2, approval)]).await;

    let expected = json!({
        "request": QUESTION, "text": "Push fix/812-login?",
        "choices": ["Push only", "Push and mark ready"],
    });
    assert_eq!(listed_question(&hub).await, expected);
    let snapshot = hub
        .operate(
            "query($id: ID!) { agentThread(id: $id) { summary { question { request text choices } } } }",
            json!({ "id": id }),
        )
        .await;
    assert_eq!(
        snapshot["data"]["agentThread"]["summary"]["question"],
        expected
    );

    let closed = json!({ "change": "closed", "request": QUESTION, "why": "answered" });
    upload(&hub, &token, &summary, &[(3, closed)]).await;
    assert_eq!(listed_question(&hub).await, Value::Null);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th185_a_question_left_out_of_the_open_requests_or_a_thread_at_work_has_none(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let hub = Daemons::at(&pool, now).await;
    let token = hub.token_for(PVE_01).await;
    let mut summary = summaries(&time(now), 1, 1, "Release notes")["summaries"][0].clone();
    let question = asked(QUESTION, "question", "Which tag?", &["v0.9", "v1.0"]);
    let open = json!({ "change": "open_requests", "requests": [QUESTION] });
    upload(&hub, &token, &summary, &[(1, question), (2, open)]).await;
    assert_eq!(listed_question(&hub).await["text"], "Which tag?");

    summary["state"] = json!("working");
    summary["revision"] = json!(2);
    upload(
        &hub,
        &token,
        &summary,
        &[(3, json!({ "change": "state", "state": "working" }))],
    )
    .await;
    assert_eq!(listed_question(&hub).await, Value::Null);

    summary["state"] = json!("needs_you");
    summary["revision"] = json!(3);
    let none_open = json!({ "change": "open_requests", "requests": [] });
    upload(&hub, &token, &summary, &[(4, none_open)]).await;
    assert_eq!(listed_question(&hub).await, Value::Null);
}
