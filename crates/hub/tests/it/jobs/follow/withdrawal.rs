//! H180: replacement, gaps and cancellation of the exact H92 operator follow, through disposable
//! PostgreSQL, the signed fake producer and the real HTTP operator route. These tests run the
//! production Hub code, not a model. Record: `docs/research/hosting/h180-observability-gaps.md`.

mod separation;
mod session;

use super::*;

const AFTER_GAP: &str = "H180-SYNTHETIC-LINE-AFTER-GAP";

fn lines(id: &Value, first: u64, texts: &[&str]) -> String {
    let entries: Vec<Value> = texts
        .iter()
        .map(|text| json!({ "text": text, "cut": false }))
        .collect();
    json!({
        "id": id, "attempt": 1, "state": "running",
        "containerFollowV1": { "firstSequence": first, "entries": entries },
    })
    .to_string()
}

fn source_gap(id: &Value, first: u64, next: u64) -> String {
    json!({
        "id": id, "attempt": 1, "state": "running",
        "containerFollowV1": { "firstSequence": first, "sourceGap": { "nextSequence": next } },
    })
    .to_string()
}

/// The terminal report of the worker with a fixed cause, as the daemon sends it.
fn ended(id: &Value, cause: &str) -> String {
    json!({
        "id": id, "attempt": 1, "state": "stopped", "result": {
            "outcome": "stopped", "cause": cause, "seconds": 0,
            "cleanup": { "isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none" },
        },
    })
    .to_string()
}

async fn report(hub: &Daemons, daemon: &str, body: &str) -> (StatusCode, Value) {
    work_post(hub, ("report", daemon), body, true).await
}

async fn page(hub: &Daemons, id: &Value, after: Option<&Value>) -> Value {
    hub.operate(GQL_PAGE, json!({ "followId": id, "after": after }))
        .await
}

/// A follow of the container `a` * 64 that the operator started, the worker claimed and the
/// ring holds the two canary lines of: the request variables and the follow ID.
async fn streaming(hub: &Daemons, daemon: &str) -> (Value, Value) {
    let (request, receipt) = started(hub).await;
    let id = receipt["followId"].clone();
    claim(hub, daemon).await;
    let (status, answer) = report(hub, daemon, &chunk(&id).to_string()).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    (request, id)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h180_a_replaced_container_ends_the_follow_and_the_receipt_never_moves(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (request, id) = streaming(&hub, &daemon).await;
    // The machine owner sees a new incarnation of the exact container: the worker ends.
    let (status, _) = report(&hub, &daemon, &ended(&id, "follow_target_lost")).await;
    assert_eq!(status, StatusCode::OK);
    let read = page(&hub, &id, None).await;
    let receipt = &read["data"]["pageContainerFollow"]["receipt"];
    assert_eq!(receipt["reason"], "TARGET_LOST", "{read}");
    assert!(!read.to_string().contains(CANARY));
    let (_, late) = report(&hub, &daemon, &chunk(&id).to_string()).await;
    assert_eq!(late["error"], "NOT_HOLDER");

    let mut moved = request.clone();
    moved["container"] = json!("b".repeat(64));
    let conflict = hub.operate(GQL_START, moved.clone()).await;
    assert_eq!(
        conflict["errors"][0]["extensions"]["code"], "CONFLICT",
        "{conflict}"
    );
    let replay = hub.operate(GQL_START, request).await;
    let replay = &replay["data"]["startContainerFollow"];
    assert_eq!(
        (&replay["followId"], &replay["state"]),
        (&id, &json!("ENDED"))
    );

    moved["request"] = json!(Uuid::new_v4());
    let fresh = hub.operate(GQL_START, moved).await;
    let fresh = fresh["data"]["startContainerFollow"]["followId"].clone();
    assert!(fresh.is_string() && fresh != id, "{fresh}");
    let offer = claim(&hub, &daemon).await;
    assert_eq!(offer["id"], fresh);
    assert_eq!(offer["parameters"]["container"], "b".repeat(64));
    let pending = page(&hub, &fresh, None).await;
    let state = &pending["data"]["pageContainerFollow"]["receipt"]["state"];
    assert_eq!(state, "PENDING", "{pending}");
    assert!(!pending.to_string().contains(CANARY));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h180_a_source_gap_stays_explicit_and_an_unexplained_jump_resets_the_follow(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (_, id) = streaming(&hub, &daemon).await;
    for (body, next) in [
        (source_gap(&id, 3, 10), 10),
        (lines(&id, 10, &[AFTER_GAP]), 11),
    ] {
        let (status, answer) = report(&hub, &daemon, &body).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        assert_eq!(answer["nextSourceSequence"], next, "{answer}");
    }
    let first = page(&hub, &id, None).await;
    let first = &first["data"]["pageContainerFollow"];
    let sequences: Vec<&Value> = first["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| &entry["sequence"])
        .collect();
    assert_eq!(sequences, [&json!("1"), &json!("2")]);
    assert!(first["gap"].is_null(), "{first}");
    let second = page(&hub, &id, Some(&first["nextCursor"])).await;
    let second = &second["data"]["pageContainerFollow"];
    let dropped = json!({ "reason": "SOURCE_DROPPED", "earliestSequence": "4" });
    assert_eq!(second["gap"], dropped, "{second}");
    let after = json!([{ "sequence": "4", "text": AFTER_GAP, "cut": false }]);
    assert_eq!(second["entries"], after);

    // A batch that starts after the next expected source sequence and declares no gap.
    let (status, answer) = report(&hub, &daemon, &lines(&id, 20, &[CANARY])).await;
    assert_eq!(status, StatusCode::OK);
    let done = json!({ "nextSourceSequence": 0, "remainingSeconds": 0 });
    assert_eq!(answer, done);
    let reset = page(&hub, &id, None).await;
    let reset = &reset["data"]["pageContainerFollow"];
    assert_eq!(reset["receipt"]["reason"], "SOURCE_RESET", "{reset}");
    let gap = json!({ "reason": "SOURCE_RESET", "earliestSequence": null });
    assert_eq!(reset["gap"], gap);
    assert_eq!(reset["entries"], json!([]));
    let text = reset.to_string();
    assert!(!text.contains(CANARY) && !text.contains(AFTER_GAP));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h180_only_the_owner_session_cancels_and_a_job_stop_cannot_reach_the_follow(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (_, id) = streaming(&hub, &daemon).await;
    let alternate = hub.sign_in().await;
    let foreign = hub
        .graphql(Some(&alternate), GQL_STOP, json!({ "id": id }))
        .await;
    assert_eq!(foreign, json!({ "data": { "stopContainerFollow": null } }));
    let job = hub
        .operate(
            "mutation($id: ID!) { stopJob(id: $id) }",
            json!({ "id": id }),
        )
        .await;
    assert_eq!(job, json!({ "data": { "stopJob": false } }));
    let (status, still) = report(&hub, &daemon, &lines(&id, 3, &[CANARY])).await;
    assert_eq!(status, StatusCode::OK, "{still}");
    assert_eq!(still["nextSourceSequence"], 4, "{still}");

    let stopped = hub.operate(GQL_STOP, json!({ "id": id })).await;
    let reason = &stopped["data"]["stopContainerFollow"]["reason"];
    assert_eq!(reason, "STOPPED", "{stopped}");
    let (_, late) = report(&hub, &daemon, &lines(&id, 4, &[CANARY])).await;
    assert_eq!(late["error"], "NOT_HOLDER");
    assert_eq!(hub.operate(GQL_STOP, json!({ "id": id })).await, stopped);
    let read = page(&hub, &id, None).await;
    assert_eq!(
        read["data"]["pageContainerFollow"]["receipt"]["reason"],
        "STOPPED"
    );
    assert!(!read.to_string().contains(CANARY));
}
