//! The "not shared" state of a read (R-NEW-codev6g, TH202, K8 Section 13.2): a node whose switch
//! of OD-THR19 is off still holds the request for reads and refuses each read with a typed state,
//! so the person learns that the content stays there, not that the node is down.

use std::time::Duration;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::reads::{MARKER, READ, daemon_post, rows_holding};
use super::{list, listed, pushed, reference};
use crate::daemon::{
    batches::time,
    harness::{Daemons, PVE_01, pushing_now},
};

/// Holds the request for reads of `PVE_01`, as its daemon does, and gives the one read it gets.
async fn polled_read(
    daemons: &Daemons,
    token: &str,
    id: Value,
) -> (Value, tokio::task::JoinHandle<Value>) {
    let node = daemons.clone();
    let node_token = token.to_owned();
    let poll = tokio::spawn(async move {
        daemon_post(
            &node,
            "/daemon/v1/sessions/reads",
            &node_token,
            &json!({ "device": PVE_01 }),
        )
        .await
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    let person = daemons.clone();
    let reading = tokio::spawn(async move { person.operate(READ, json!({ "id": id })).await });
    let (status, body) = poll.await.unwrap();
    assert_eq!(status, StatusCode::OK, "{body}");
    let asked: Value = serde_json::from_str(&body).unwrap();
    (asked["reads"][0]["read"].clone(), reading)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th202_a_node_that_does_not_share_its_content_says_so_and_is_not_down(pool: PgPool) {
    // R-NEW-codev6g: with the switch of OD-THR19 off, the node still holds the request for reads
    // and answers `not_shared`; the person sees that state, not `NODE_DOWN`.
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    pushed(
        &daemons,
        &token,
        (PVE_01, now),
        list(1, &[reference("a1", "github.com/acme/app", &time(now))]),
    )
    .await;
    let id =
        listed(&daemons, &daemons.operator, json!({ "first": 50 })).await["nodes"][0]["id"].clone();

    let (read, reading) = polled_read(&daemons, &token, id.clone()).await;
    let refusal = json!({ "device": PVE_01, "read": read, "state": "not_shared" });
    assert_eq!(
        daemon_post(&daemons, "/daemon/v1/sessions/content", &token, &refusal)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    let answer = reading.await.unwrap();
    assert!(answer["errors"].is_null(), "{answer}");
    let given = &answer["data"]["agentSessionContent"];
    assert_eq!(
        (&given["state"], &given["entries"], &given["more"]),
        (&json!("NOT_SHARED"), &json!([]), &json!(false))
    );

    // A refusal that carries content breaks K8 Section 13.2: the read ends, and nothing is kept.
    let (read, reading) = polled_read(&daemons, &token, id).await;
    let broken = json!({
        "device": PVE_01,
        "read": read,
        "state": "not_shared",
        "entries": [{ "sequence": 1, "content": { "change": "said", "text": MARKER } }],
    });
    let (status, body) =
        daemon_post(&daemons, "/daemon/v1/sessions/content", &token, &broken).await;
    assert_eq!(
        (status, body.contains(MARKER)),
        (StatusCode::BAD_REQUEST, false)
    );
    let answer = reading.await.unwrap();
    let given = &answer["data"]["agentSessionContent"];
    assert_eq!(
        (&given["state"], &given["entries"]),
        (&json!("UNAVAILABLE"), &json!([]))
    );
    assert_eq!(rows_holding(&pool, MARKER).await, Vec::<String>::new());
}
