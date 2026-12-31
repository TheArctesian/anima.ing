//! What the lead reads (WKS-013, WKS-014), and that its answer always fits the route.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Desk, PROJECT, PROPOSE, READ, REPOSITORY, ROUTE, SUMMARISE, input, proposal};
use crate::{
    bots::{OTHER_PROJECT, OTHER_REPOSITORY},
    daemon::harness::PVE_01,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_the_text_says_who_wrote_each_part_and_the_facts(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let mut wanted = input("Billing");
    wanted["brief"]["notPartOfIt"] = json!("The shop.");
    let lead = desk.leading("lead", wanted).await;
    let first = desk.streams.piece(&lead.workstream, "First").await;
    let thread = desk.streams.thread("working").await;
    let link = json!({ "threadId": thread });
    let linked = desk.streams.link(&first, link).await;
    assert!(linked["errors"].is_null(), "{linked}");
    let mut next = proposal("k-1");
    next["waitsFor"] = json!([first]);
    desk.done(&lead, PROPOSE, next).await;
    desk.done(&lead, SUMMARISE, json!({ "text": "Half." }))
        .await;

    let read = desk.read(&lead).await;
    assert_eq!(read["cut"], Value::Null, "{read}");
    assert_eq!(
        (&read["state"], &read["level"]),
        (&json!("ACTIVE"), &json!("WORK"))
    );
    assert_eq!(read["brief"]["by"], "person");
    assert_eq!(read["brief"]["purpose"], "Move the invoices.");
    assert_eq!(read["brief"]["notPartOfIt"], "The shop.");
    assert_eq!(read["summary"], "Half.");
    assert_eq!(read["pieceCount"], 2);
    let [one, two] = [&read["pieces"][0], &read["pieces"][1]];
    assert_eq!(
        (&one["by"], &one["state"]),
        (&json!("person"), &json!("WORKING"))
    );
    assert_eq!(
        (&two["by"], &two["state"]),
        (&json!("agent"), &json!("PROPOSED"))
    );
    assert_eq!(two["serves"], "The purpose names the invoices.");
    assert_eq!(two["waitsFor"], json!([first]));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k10_6_5_e_the_largest_workstream_fits_and_says_what_was_cut(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    // Each quote takes four bytes in the JSON of the JSON, which is the most of a character here.
    for insert in [
        "INSERT INTO workstreams.pieces (id, workstream_id, position, title, description, \
         finish_line, standing, serves, drop_proposed, created_at, changed_at) \
         SELECT gen_random_uuid(), $1::uuid, n, repeat('\"', 120), repeat('\"', 8000), \
         repeat('\"', 2000), CASE WHEN n > 300 THEN 'accepted' ELSE 'dropped' END, \
         repeat('\"', 2000), repeat('\"', 2000), now(), now() FROM generate_series(1, 500) AS n",
        "INSERT INTO workstreams.decisions (id, workstream_id, revision, question, options, \
         recommendation, asked_at) SELECT gen_random_uuid(), $1::uuid, 1, repeat('\"', 2000), \
         ARRAY[repeat('\"', 500), 'No'], repeat('\"', 2000), now() FROM generate_series(1, 300)",
        "UPDATE workstreams.workstreams SET summary = repeat('\"', 8000), summary_at = now() \
         WHERE id = $1::uuid",
    ] {
        sqlx::query(insert)
            .bind(lead.workstream.as_str())
            .execute(&pool)
            .await
            .unwrap();
    }
    let body = json!({ "device": PVE_01, "thread": lead.thread,
        "call": { "name": READ, "arguments": {} } });
    let (status, kept, text) = desk.send(&desk.token, ROUTE, &body).await;
    assert_eq!((status, kept.as_str()), (StatusCode::OK, "no-store"));
    assert!(text.len() <= 1024 * 1024, "{} bytes", text.len());
    let said: Value = serde_json::from_str(&text).unwrap();
    let read: Value = serde_json::from_str(said["content"].as_str().unwrap()).unwrap();
    let cut = read["cut"].as_str().unwrap();
    assert!(cut.starts_with("The workstream is too large to show in full."));
    assert_eq!(
        (&read["pieceCount"], &read["decisionCount"]),
        (&json!(500), &json!(300))
    );
    let pieces = read["pieces"].as_array().unwrap();
    assert_eq!(pieces.len(), 40);
    assert!(pieces.iter().all(|piece| piece["state"] == "ACCEPTED"));
    let shown = pieces[0]["description"].as_str().unwrap();
    assert!(shown.ends_with("... (cut)"), "{shown}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_the_read_names_the_repositories_that_a_proposal_takes(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let mut wanted = input("Billing");
    wanted["merges"] = json!([{ "repositoryId": REPOSITORY, "branch": "dev", "method": "SQUASH" }]);
    let lead = desk.leading("lead", wanted).await;
    // One that GitHub stopped listing: a proposal takes it, so it is here, after the others.
    for (id, project, number, gone) in [
        (Uuid::now_v7(), PROJECT, "3", true),
        (Uuid::now_v7(), PROJECT, "4", false),
        (Uuid::now_v7(), OTHER_PROJECT, "5", false),
    ] {
        sqlx::query(
            "INSERT INTO projects.repositories (id, project_id, forge, external_id, full_name, \
             html_url, private, archived, fork, original, first_seen_at, updated_at, gone_at) \
             VALUES ($1, $2::uuid, 'github', $3, 'acme/repo-' || $3, 'https://github.com/x/y', \
             false, false, false, '{}', now(), now(), CASE WHEN $4 THEN now() END)",
        )
        .bind(id)
        .bind(project)
        .bind(number)
        .bind(gone)
        .execute(&pool)
        .await
        .unwrap();
    }
    let read = desk.read(&lead).await;
    let listed = read["repositories"].as_array().unwrap();
    let names: Vec<_> = listed.iter().map(|one| &one["name"]).collect();
    assert_eq!(names, ["acme/repo-1", "acme/repo-4", "acme/repo-3"]);
    assert_eq!(
        listed[0],
        json!({ "id": REPOSITORY, "name": "acme/repo-1", "project": PROJECT, "branch": "dev" })
    );
    assert_eq!(listed[1]["branch"], Value::Null);
    for (at, one) in listed.iter().enumerate() {
        let mut naming = proposal(&format!("k-{at}"));
        naming["repositoryId"] = one["id"].clone();
        desk.done(&lead, PROPOSE, naming).await;
    }
    let hidden = read.to_string();
    assert!(!hidden.contains(OTHER_REPOSITORY), "{hidden}");
    let mut foreign = proposal("k-9");
    foreign["repositoryId"] = json!(OTHER_REPOSITORY);
    desk.refused(&lead, PROPOSE, foreign).await;
}
