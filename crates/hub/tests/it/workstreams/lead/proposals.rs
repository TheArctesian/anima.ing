//! What the calls of a lead write (WKS-008, WKS-014 to WKS-018, WKS-022, WKS-033), and that a
//! repeat makes nothing twice.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    ASK, Desk, Lead, MOVE, PROPOSE, PROPOSE_DROP, REPOSITORY, SUMMARISE, input, proposal, question,
};
use crate::bots::OTHER_REPOSITORY;

const LEVELS: [&str; 3] = ["PROPOSE", "WORK", "FULL_AUTO"];

/// The titles of the pieces in the order of the work.
async fn titles(desk: &Desk, lead: &Lead) -> Vec<String> {
    let stream = desk.get(lead).await;
    let pieces = stream["pieces"].as_array().unwrap().iter();
    pieces
        .map(|piece| piece["title"].as_str().unwrap().to_owned())
        .collect()
}

/// The entries of the run: the actor, the kind, the token kind and the change.
async fn entries(pool: &PgPool) -> Vec<(String, String, Option<String>, Value)> {
    sqlx::query_as(
        "SELECT operator_id::text, actor_kind, token_kind, change FROM events.audit_log \
         WHERE target_type = 'workstream' AND change->>'runId' IS NOT NULL ORDER BY at, id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_015_a_proposal_waits_for_the_person_and_says_what_it_serves(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let first = desk.streams.piece(&lead.workstream, "First").await;
    let mut wanted = proposal("k-1");
    wanted["repositoryId"] = json!(REPOSITORY);
    wanted["waitsFor"] = json!([first]);
    let said = desk.done(&lead, PROPOSE, wanted).await;

    let piece = desk.get(&lead).await["pieces"][1].clone();
    let id = piece["id"].as_str().unwrap();
    assert!(said.contains(id), "{said}");
    assert_eq!(piece["state"], "PROPOSED");
    assert_eq!(piece["createdByLead"], true);
    assert_eq!(piece["serves"], "The purpose names the invoices.");
    assert_eq!(piece["repositoryId"], REPOSITORY);
    assert_eq!(piece["waitsFor"], json!([first]));
    let request: Option<uuid::Uuid> =
        sqlx::query_scalar("SELECT request FROM workstreams.pieces WHERE id = $1::uuid")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(request, None);
    let written = entries(&pool).await;
    let [(actor, kind, token, change)] = written.as_slice() else {
        panic!("one entry: {written:?}");
    };
    assert_eq!(json!(actor), lead.bot);
    assert_eq!((kind.as_str(), token), ("agent", &None));
    assert_eq!(change["action"], "workstream.piece.propose");
    assert_eq!(change["runId"], json!(lead.run));
    assert_eq!(change["pieceId"], id);

    let mut foreign = proposal("k-2");
    foreign["repositoryId"] = json!(OTHER_REPOSITORY);
    let other = desk.refused(&lead, PROPOSE, foreign.clone()).await;
    foreign["repositoryId"] = json!(uuid::Uuid::now_v7());
    let none = desk.refused(&lead, PROPOSE, foreign).await;
    assert_eq!(other, none, "the lead does not learn which IDs exist");
    assert_eq!(titles(&desk, &lead).await.len(), 2);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_022_a_question_stays_open_and_its_pieces_wait_for_the_person(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let piece = desk.streams.piece(&lead.workstream, "First").await;
    let mut wanted = question("k-1");
    wanted["pieces"] = json!([piece]);
    wanted["recommendation"] = json!("Keep them.");
    let said = desk.done(&lead, ASK, wanted.clone()).await;
    assert_eq!(desk.done(&lead, ASK, wanted).await, said, "a repeat");

    let stream = desk.get(&lead).await;
    assert_eq!(stream["decisions"].as_array().unwrap().len(), 1);
    let asked = &stream["decisions"][0];
    assert!(said.contains(asked["id"].as_str().unwrap()), "{said}");
    assert_eq!(asked["answer"], Value::Null);
    assert_eq!(asked["pieceIds"], json!([piece]));
    assert_eq!(asked["options"], json!(["Keep them", "New ones"]));
    let id = asked["id"].as_str().unwrap().parse().unwrap();
    let answered = desk.streams.answer(id, 1, "Keep them").await;
    assert!(answered["errors"].is_null(), "{answered}");
    let decided = desk.read(&lead).await["decisions"][0].clone();
    assert_eq!(decided["answer"], "Keep them");
    assert_eq!(decided["decidedBy"], "person");
    // The lead reads that the words of an answer are of an agent, so the hub takes no other words.
    let own = desk.streams.answer(id, 2, "Ask the tax office.").await;
    assert_eq!(own["errors"][0]["extensions"]["code"], "VALIDATION");
    let from = desk.read(&lead).await["textFrom"].clone();
    let from = from.as_str().unwrap();
    assert!(from.contains("an agent wrote its words"), "{from}");
    assert_eq!(entries(&pool).await.len(), 1);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_008_a_move_changes_the_order_and_the_same_place_changes_nothing(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let mut pieces = Vec::new();
    for title in ["One", "Two", "Three"] {
        pieces.push(desk.streams.piece(&lead.workstream, title).await);
    }
    let after = json!({ "piece": pieces[0], "after": pieces[1] });
    let said = desk.done(&lead, MOVE, after.clone()).await;
    assert_eq!(titles(&desk, &lead).await, ["Two", "One", "Three"]);
    let before = desk.get(&lead).await;
    assert_eq!(desk.done(&lead, MOVE, after).await, said, "a repeat");
    assert_eq!(desk.get(&lead).await, before);
    assert_eq!(entries(&pool).await.len(), 1);
    desk.done(&lead, MOVE, json!({ "piece": pieces[2] })).await;
    assert_eq!(titles(&desk, &lead).await, ["Three", "Two", "One"]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_015_each_decision_of_the_person_takes_the_proposal_to_drop_away(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    for decision in ["ACCEPT", "DROP", "DONE"] {
        let piece = desk.streams.piece(&lead.workstream, decision).await;
        let marked = json!({ "piece": piece, "reason": "The shop has it." });
        let said = desk.done(&lead, PROPOSE_DROP, marked.clone()).await;
        assert_eq!(desk.done(&lead, PROPOSE_DROP, marked).await, said);
        let shown = async || {
            let stream = desk.get(&lead).await;
            let pieces = stream["pieces"].as_array().unwrap().clone();
            pieces.into_iter().find(|one| one["id"] == piece).unwrap()
        };
        let before = shown().await;
        assert_eq!(before["dropProposed"], "The shop has it.");
        assert_eq!(before["state"], "ACCEPTED", "it drops nothing");
        let decided = desk.streams.decide(&piece, decision).await;
        assert!(decided["errors"].is_null(), "{decided}");
        assert_eq!(shown().await["dropProposed"], Value::Null, "{decision}");
    }
    assert_eq!(entries(&pool).await.len(), 3, "one for each piece");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_the_summary_is_replaced_and_a_repeat_writes_nothing(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    assert_eq!(desk.get(&lead).await["summaryAt"], Value::Null);
    for text in ["One.", "Two.\nLines.", "Two.\nLines."] {
        desk.done(&lead, SUMMARISE, json!({ "text": text })).await;
    }
    let stream = desk.get(&lead).await;
    assert_eq!(stream["summary"], "Two.\nLines.");
    assert!(stream["summaryAt"].is_string(), "{stream}");
    assert_eq!(stream["revision"], 1, "a save of the person still fits");
    assert_eq!(entries(&pool).await.len(), 2);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_a_repeat_makes_nothing_twice_also_at_the_same_time(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let (one, two) = tokio::join!(
        desk.done(&lead, PROPOSE, proposal("k-1")),
        desk.done(&lead, PROPOSE, proposal("k-1")),
    );
    assert_eq!(one, two);
    assert_eq!(desk.done(&lead, PROPOSE, proposal("k-1")).await, one);
    assert_eq!(titles(&desk, &lead).await.len(), 1);
    assert_eq!(entries(&pool).await.len(), 1);
    let taken = desk.refused(&lead, ASK, question("k-1")).await;
    assert!(taken.starts_with("You used that key"), "{taken}");
    desk.done(&lead, ASK, question("k-2")).await;
    let taken = desk.refused(&lead, PROPOSE, proposal("k-2")).await;
    assert!(taken.starts_with("You used that key"), "{taken}");
    desk.done(&lead, PROPOSE, proposal("k-3")).await;
    assert_eq!(titles(&desk, &lead).await.len(), 2);
}

/// WKS-015, WKS-018: the names and the shapes that a program could try at each level.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_015_no_level_lets_a_call_take_the_word_of_the_person(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    for level in LEVELS {
        let mut wanted = if level == "FULL_AUTO" {
            super::super::full_auto(level)
        } else {
            input(level)
        };
        wanted["level"] = json!(level);
        let lead = desk
            .leading(&level.to_lowercase().replace('_', "-"), wanted)
            .await;
        desk.done(&lead, PROPOSE, proposal("k-1")).await;
        desk.done(&lead, ASK, question("k-2")).await;
        let before = desk.get(&lead).await;
        let piece = &before["pieces"][0]["id"];
        let asked = &before["decisions"][0]["id"];
        for (tool, arguments) in [
            ("anima_workstream_piece_accept", json!({ "piece": piece })),
            ("anima_workstream_piece_drop", json!({ "piece": piece })),
            ("anima_workstream_piece_finish", json!({ "piece": piece })),
            (
                "anima_workstream_question_answer",
                json!({ "question": asked, "answer": "New ones" }),
            ),
            (
                "anima_workstream_level_set",
                json!({ "level": "FULL_AUTO" }),
            ),
            (
                "decideWorkstreamPiece",
                json!({ "id": piece, "decision": "ACCEPT" }),
            ),
            (SUMMARISE, json!({ "text": "x", "level": "FULL_AUTO" })),
            (
                PROPOSE_DROP,
                json!({ "piece": piece, "reason": "x", "decision": "DROP" }),
            ),
            (
                PROPOSE,
                json!({ "key": "k-9", "title": "x", "serves": "x", "standing": "accepted" }),
            ),
            (
                ASK,
                json!({ "key": "k-9", "question": "x", "options": ["a", "b"], "answer": "a" }),
            ),
        ] {
            desk.refused(&lead, tool, arguments).await;
        }
        assert_eq!(desk.get(&lead).await, before, "{level}");
        assert_eq!(before["level"], level);
        assert_eq!(before["pieces"][0]["state"], "PROPOSED", "{level}");
        assert_eq!(before["decisions"][0]["answer"], Value::Null);
    }
}

/// WKS-001: a lead that writes again and again does not keep the person from a pause or a change.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_001_no_write_of_the_lead_makes_a_change_of_the_person_stale(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let one = desk.streams.piece(&lead.workstream, "One").await;
    let two = desk.streams.piece(&lead.workstream, "Two").await;
    let read = desk.get(&lead).await["revision"].clone();
    for (tool, arguments) in [
        (MOVE, json!({ "piece": two })),
        (MOVE, json!({ "piece": one })),
        (PROPOSE, proposal("k-1")),
        (ASK, question("k-2")),
        (PROPOSE_DROP, json!({ "piece": one, "reason": "No." })),
        (SUMMARISE, json!({ "text": "Ready." })),
    ] {
        desk.done(&lead, tool, arguments).await;
        assert_eq!(desk.get(&lead).await["revision"], read, "{tool}");
    }
    let pause = "mutation($id: ID!, $revision: Int!) { \
        setWorkstreamState(id: $id, revision: $revision, state: PAUSED) { state } }";
    let variables = json!({ "id": lead.workstream, "revision": read });
    let paused = desk.streams.post(pause, variables).await;
    let state = &paused["data"]["setWorkstreamState"]["state"];
    assert_eq!(state, "PAUSED", "{paused}");
}
