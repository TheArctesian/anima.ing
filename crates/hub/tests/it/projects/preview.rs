//! The custom social preview of a repository, end to end with a GitHub double (PRO-074, task
//! PL4; K-E1 Section 1a): the hub asks GitHub's GraphQL API which repositories have a custom
//! preview, fetches each such image with no token, keeps a copy, and gives it in K1.

use std::sync::Arc;

use anima_hub::{clock::FixedClock, engine::sources::Outcome, fleet::targets::AddressPolicy};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    Kit,
    github::{Repo, files, list},
    kit, kit_with,
};
use crate::{
    hub::start,
    sources::stub::{Heard, Reply},
};

const PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0xFF,
];
/// The image host is the stub in tests; the path and the query are kept.
const IMAGE_PATH: &str = "/1/0b5c-4d7e";
const TOKEN: &str = "PREVIEWSECRET42";

fn image_address(path: &str) -> String {
    format!("https://repository-images.githubusercontent.com{path}?token={TOKEN}")
}

/// GitHub's answer: `me/custom` has a custom preview, `me/plain` the image GitHub makes.
fn previews(stub: &crate::sources::stub::Stub, custom: bool, path: &str) {
    let nodes = json!([
        { "id": "R_1", "usesCustomOpenGraphImage": custom, "openGraphImageUrl": image_address(path) },
        { "id": "R_2", "usesCustomOpenGraphImage": false,
          "openGraphImageUrl": "https://opengraph.githubassets.com/1/me/plain" },
    ]);
    stub.reply_to(
        "POST",
        "/graphql",
        Reply {
            status: 200,
            headers: Vec::new(),
            body: json!({ "data": { "nodes": nodes } }).to_string(),
        },
    );
}

/// An account whose GitHub lists `me/custom` and `me/plain`, before its first run.
async fn scripted(kit: &Kit) -> anima_hub::ids::SourceAccountId {
    let account = kit.connect().await;
    let custom = Repo::new(1, "me/custom");
    let plain = Repo::new(2, "me/plain");
    for repo in [&custom, &plain] {
        files(&kit.stub, &repo.full_name, &[], &[]);
    }
    list(&kit.stub, &[custom, plain]);
    previews(&kit.stub, true, IMAGE_PATH);
    kit.stub.image(IMAGE_PATH, PNG);
    account
}

async fn synced(kit: &Kit) -> anima_hub::ids::SourceAccountId {
    let account = scripted(kit).await;
    assert_eq!(kit.run(account).await, Some(Outcome::Ok));
    account
}

/// Each repository's id and `preview`, by full name.
async fn shown(kit: &Kit) -> Vec<(String, String, Value)> {
    let response = kit
        .post(
            "{ projects(first: 50) { edges { node { repositories { id fullName \
             preview { mediaType byteSize data } } } } } }",
            json!({}),
        )
        .await;
    assert!(response["errors"].is_null(), "{response}");
    let mut found = Vec::new();
    for edge in response["data"]["projects"]["edges"].as_array().unwrap() {
        for repository in edge["node"]["repositories"].as_array().unwrap() {
            found.push((
                repository["fullName"].as_str().unwrap().to_owned(),
                repository["id"].as_str().unwrap().to_owned(),
                repository["preview"].clone(),
            ));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn preview_of<'a>(shown: &'a [(String, String, Value)], name: &str) -> &'a Value {
    &shown.iter().find(|(full, _, _)| full == name).unwrap().2
}

fn image_requests(heard: &[Heard]) -> Vec<&Heard> {
    heard
        .iter()
        .filter(|heard| heard.path.starts_with(IMAGE_PATH))
        .collect()
}

async fn stored_previews(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM projects.repository_previews")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn pro_074_a_custom_preview_gives_its_image_and_github_s_own_image_gives_none(pool: PgPool) {
    let kit = kit(&pool).await;
    synced(&kit).await;

    let shown = shown(&kit).await;

    assert_eq!(
        preview_of(&shown, "me/custom"),
        &json!({ "mediaType": "image/png", "byteSize": PNG.len(), "data": STANDARD.encode(PNG) })
    );
    assert_eq!(preview_of(&shown, "me/plain"), &Value::Null);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_socialpreview_the_image_host_gets_no_token_and_the_query_is_the_declared_one(
    pool: PgPool,
) {
    let kit = kit(&pool).await;
    let account = synced(&kit).await;
    let heard = kit.stub.with(|s| s.heard.clone());

    let images = image_requests(&heard);
    assert_eq!(images.len(), 1);
    let image = images[0];
    assert_eq!(image.method, "GET");
    assert!(
        image.header("authorization").is_empty(),
        "no Authorization to the image host"
    );
    assert!(
        image.header("x-github-api-version").is_empty(),
        "no header of the source"
    );
    assert_eq!(
        image.header("accept"),
        [b"image/png, image/jpeg, image/gif, image/webp".as_slice()]
    );
    let query = heard.iter().find(|h| h.path == "/graphql").unwrap();
    assert_eq!(query.method, "POST");
    assert!(query.header("authorization")[0].starts_with(b"Bearer "));
    let body: Value = serde_json::from_slice(&query.body).unwrap();
    assert_eq!(body["query"], provider_github::DECLARATION.queries[0]);
    assert_eq!(body["variables"], json!({ "ids": ["R_1", "R_2"] }));

    let state: String = sqlx::query_scalar("SELECT sync_state::text FROM sources.accounts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(
        !state.contains(TOKEN),
        "the address stays only until the fetch"
    );
    let runs: String = sqlx::query_scalar(
        "SELECT coalesce(string_agg(problems::text || coalesce(error, ''), ''), '') \
         FROM sources.sync_runs WHERE account_id = $1",
    )
    .bind(account)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        !runs.contains(TOKEN) && !runs.contains("githubusercontent"),
        "{runs}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn src_012_the_same_preview_is_not_fetched_or_written_again(pool: PgPool) {
    let kit = kit(&pool).await;
    let account = synced(&kit).await;

    assert_eq!(kit.run(account).await, Some(Outcome::Ok));

    let heard = kit.stub.with(|s| s.heard.clone());
    assert_eq!(
        image_requests(&heard).len(),
        1,
        "the same address is not fetched again"
    );
    let (_, _, inserted, changed, _, removed, _) = crate::sources::last_run(&pool, account).await;
    assert_eq!((inserted, changed, removed), (0, 0, 0));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn pro_074_a_removed_preview_or_a_left_out_repository_keeps_no_copy(pool: PgPool) {
    let kit = kit(&pool).await;
    let account = synced(&kit).await;
    assert_eq!(stored_previews(&pool).await, 1);

    previews(&kit.stub, false, IMAGE_PATH);
    assert_eq!(kit.run(account).await, Some(Outcome::Ok));
    assert_eq!(preview_of(&shown(&kit).await, "me/custom"), &Value::Null);

    previews(&kit.stub, true, "/1/new-image");
    kit.stub.image("/1/new-image", PNG);
    assert_eq!(kit.run(account).await, Some(Outcome::Ok));
    assert_eq!(stored_previews(&pool).await, 1);
    let shown = shown(&kit).await;
    let id = &shown
        .iter()
        .find(|(name, _, _)| name == "me/custom")
        .unwrap()
        .1;
    let left = kit.leave_out(id, true).await;
    assert!(left["errors"].is_null(), "{left}");
    assert_eq!(stored_previews(&pool).await, 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_socialpreview_an_image_host_at_a_refused_address_gets_nothing_and_the_run_goes_on(
    pool: PgPool,
) {
    // The stub is on loopback, which the hub's own address policy refuses.
    let kit = kit_with(
        &pool,
        Arc::new(FixedClock(start())),
        AddressPolicy::default(),
    )
    .await;
    let account = synced(&kit).await;

    let heard = kit.stub.with(|s| s.heard.clone());
    assert!(
        image_requests(&heard).is_empty(),
        "nothing is sent to a refused address"
    );
    assert_eq!(preview_of(&shown(&kit).await, "me/custom"), &Value::Null);
    let problems: Value = sqlx::query_scalar(
        "SELECT problems FROM sources.sync_runs WHERE account_id = $1 \
         ORDER BY started_at DESC LIMIT 1",
    )
    .bind(account)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(problems[0]["code"], "preview_unavailable", "{problems}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn pro_074_bytes_that_are_no_image_are_not_kept(pool: PgPool) {
    let kit = kit(&pool).await;
    let account = kit.connect().await;
    let custom = Repo::new(1, "me/custom");
    files(&kit.stub, &custom.full_name, &[], &[]);
    list(&kit.stub, &[custom]);
    previews(&kit.stub, true, IMAGE_PATH);
    kit.stub
        .image(IMAGE_PATH, b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>");

    assert_eq!(kit.run(account).await, Some(Outcome::Ok));

    assert_eq!(stored_previews(&pool).await, 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn k_e1_1a_the_stored_slice_holds_no_image_address_while_the_fetch_waits(pool: PgPool) {
    let kit = kit(&pool).await;
    let account = scripted(&kit).await;
    // Runs when the image is asked for: after the query page is stored, before the fetch.
    kit.stub.hook(
        IMAGE_PATH,
        "CREATE TABLE public.state_at_fetch AS SELECT sync_state::text AS state FROM sources.accounts",
    );

    assert_eq!(kit.run(account).await, Some(Outcome::Ok));

    let states: Vec<String> = sqlx::query_scalar("SELECT state FROM public.state_at_fetch")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(states.len(), 1);
    assert!(
        states[0].contains("previews"),
        "the query page was stored: {}",
        states[0]
    );
    assert!(!states[0].contains(TOKEN), "{}", states[0]);
    assert!(!states[0].contains("githubusercontent"), "{}", states[0]);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn pro_074_a_repository_that_github_no_longer_lists_keeps_no_copy(pool: PgPool) {
    let kit = kit(&pool).await;
    let account = synced(&kit).await;
    assert_eq!(stored_previews(&pool).await, 1);

    list(&kit.stub, &[Repo::new(2, "me/plain")]);
    assert_eq!(kit.run(account).await, Some(Outcome::Ok));

    let gone: i64 =
        sqlx::query_scalar("SELECT count(*) FROM projects.repositories WHERE gone_at IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(gone, 1);
    assert_eq!(stored_previews(&pool).await, 0);
}
