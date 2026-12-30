//! The limits of the route and of what a lead may leave for the person (K10 Section 6.5 E).

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{ASK, Desk, Lead, MOVE, PROPOSE, READ, ROUTE, SUMMARISE, input, proposal, question};
use crate::daemon::harness::PVE_01;

/// `count` proposed pieces, or open questions, as calls of an older run left them.
async fn filled(pool: &PgPool, lead: &Lead, insert: &str) {
    sqlx::query(insert)
        .bind(lead.workstream.as_str())
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_the_repeat_of_a_call_works_when_the_workstream_is_full(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let piece = desk.done(&lead, PROPOSE, proposal("k-1")).await;
    let asked = desk.done(&lead, ASK, question("k-2")).await;
    filled(
        &pool,
        &lead,
        "INSERT INTO workstreams.pieces (id, workstream_id, position, title, description, \
         finish_line, standing, created_at, changed_at) SELECT gen_random_uuid(), $1::uuid, \
         n + 1, 'Older', '', '', 'proposed', now(), now() FROM generate_series(1, 49) AS n",
    )
    .await;
    filled(
        &pool,
        &lead,
        "INSERT INTO workstreams.decisions (id, workstream_id, revision, question, options, \
         asked_at) SELECT gen_random_uuid(), $1::uuid, 1, 'Older?', '{a,b}', now() \
         FROM generate_series(1, 19)",
    )
    .await;
    let full = desk.refused(&lead, PROPOSE, proposal("k-3")).await;
    assert_eq!(
        full,
        "50 pieces wait for the person to accept them. Propose no more now."
    );
    let full = desk.refused(&lead, ASK, question("k-4")).await;
    assert_eq!(full, "20 questions wait for the person. Ask no more now.");
    assert_eq!(desk.done(&lead, PROPOSE, proposal("k-1")).await, piece);
    assert_eq!(desk.done(&lead, ASK, question("k-2")).await, asked);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_009_a_finished_workstream_is_only_read(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let piece = desk.streams.piece(&lead.workstream, "First").await;
    let finish = "mutation($id: ID!) { \
        setWorkstreamState(id: $id, revision: 1, state: FINISHED) { id } }";
    let finished = desk.streams.post(finish, json!({ "id": lead.workstream }));
    let finished = finished.await;
    assert!(finished["errors"].is_null(), "{finished}");
    for (tool, arguments) in [
        (PROPOSE, proposal("k-1")),
        (ASK, question("k-1")),
        (MOVE, json!({ "piece": piece })),
        (SUMMARISE, json!({ "text": "Late." })),
    ] {
        let words = desk.refused(&lead, tool, arguments).await;
        assert_eq!(
            words,
            "The person finished this workstream. You can only read it."
        );
    }
    assert_eq!(desk.read(&lead).await["state"], "FINISHED");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k10_6_5_e_a_run_calls_60_times_in_a_minute_and_a_list_counts(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let next = desk.leading("other", input("Shop")).await;
    for turn in 0..30 {
        let list = desk.asked(lead.thread, json!({ "list": true })).await;
        assert_eq!(list.0, StatusCode::OK, "{turn}");
        // A refused call counts too.
        desk.refused(&lead, "nothing", json!({})).await;
    }
    let text = json!({ "text": "Late." });
    let (status, body) = desk.calls(&lead, SUMMARISE, text.clone()).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body, json!({ "error": "RATE_LIMITED" }));
    assert_eq!(desk.get(&lead).await["summary"], Value::Null);
    desk.done(&next, SUMMARISE, text.clone()).await;
    desk.hub.clock.advance(TimeDelta::seconds(60));
    desk.done(&lead, SUMMARISE, text).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k10_6_5_e_a_request_of_a_different_shape_is_malformed(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let call = json!({ "name": READ, "arguments": {} });
    for ask in [
        json!({}),
        json!({ "list": false }),
        json!({ "list": true, "call": call }),
        json!({ "list": true, "workstream": lead.workstream }),
        json!({ "call": { "name": READ, "arguments": {}, "workstream": lead.workstream } }),
        json!({ "call": { "arguments": {} } }),
    ] {
        let (status, body) = desk.asked(lead.thread, ask.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{ask}");
        assert_eq!(body, json!({ "error": "MALFORMED" }), "{ask}");
    }
    let long = json!({ "device": PVE_01, "thread": lead.thread,
        "call": { "name": SUMMARISE, "arguments": { "text": "x".repeat(65 * 1024) } } });
    let (status, _, body) = desk.send(&desk.token, ROUTE, &long).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{body}");
    for arguments in [json!([]), json!("x"), json!({ "extra": 1 })] {
        let words = desk.refused(&lead, READ, arguments).await;
        assert_eq!(words, "The arguments do not fit the schema of the tool.");
    }
}
