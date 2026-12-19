//! Metadata collisions: one name, one address or one word for two different things (H95, H97, H102). Production
//! code, except the calls of the model `evidence::variant_of`.

use anima_hub::fleet::compute::library::{self, Error};
use serde_json::{Value, json};
use uuid::Uuid;

use super::super::super::{Work, copies, model};
use super::super::{adopted, finish, key, model_claim, model_report, state, use_found};
use super::evidence::{Evidence, Gap, variant_of};
use super::{Listings, add, catalogue, credential, route, validated, wanted};
use crate::{
    daemon::harness::{Daemons, PVE_01},
    hub::start,
};

async fn variant_ids(pool: &sqlx::PgPool, copy: &Value) -> (Option<Uuid>, Option<Uuid>) {
    let copy: Uuid = copy
        .as_str()
        .and_then(|id| id.parse().ok())
        .expect("a copy ID");
    sqlx::query_as(
        "SELECT c.variant_id, v.id FROM compute.copies c
         LEFT JOIN compute.models m ON m.name = c.model
         LEFT JOIN compute.variants v ON v.model_id = m.id AND v.tag = c.tag
         WHERE c.id = $1",
    )
    .bind(copy)
    .fetch_one(pool)
    .await
    .expect("the copy and its variant")
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h181_a_second_repository_under_the_same_name_serves_the_old_copy_as_the_new_variant(
    pool: sqlx::PgPool,
) {
    let listings = Listings::default();
    add(&pool, &listings, "unsloth/Synthetic-A-GGUF", "synthetic").await;
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let copy = validated(&work, &token, "synthetic:q4_k_m").await;
    let (took, now) = variant_ids(&pool, &copy).await;
    assert!(matches!(variant_of(took, now), Evidence::Known(_)));

    let replaced = add(&pool, &listings, "unsloth/Synthetic-B-GGUF", "synthetic").await;
    assert_eq!(listings.files_read(), 0, "the Hub read no file");
    assert_eq!(replaced.variants.len(), 1);
    assert_eq!(replaced.variants[0].repository, "unsloth/Synthetic-B-GGUF");
    let hub = Daemons::served(&pool, start()).await;
    let held = hub
        .operate(
            "{ modelCopies { id repository revision state } }",
            json!({}),
        )
        .await;
    assert_eq!(
        held["data"]["modelCopies"],
        json!([{ "id": copy, "repository": "unsloth/Synthetic-A-GGUF",
            "revision": "a".repeat(40), "state": "VALIDATED" }])
    );
    let listed = catalogue(&hub).await;
    assert_eq!(
        listed[0]["anima"]["variants"],
        json!([{ "tag": "q4_k_m", "sizeBytes": 200,
            "copies": [{ "node": { "id": PVE_01 }, "copyState": "validated", "load": "ready" }] }]),
        "gap: the catalogue gives the size of variant B and the copy of variant A as one validated variant"
    );
    let key = credential(&hub).await;
    let routed = route(&hub, &key, "synthetic:q4_k_m").await;
    assert_eq!(
        (&routed["resolved"]["copy"], &routed["choice"]),
        (&copy, &json!("loaded")),
        "gap: a request for the variant of B goes to the files of A"
    );

    let (took, now) = variant_ids(&pool, &copy).await;
    assert_ne!(took, now, "a re-read gives the variant a new identifier");
    assert_eq!(
        variant_of(took, now),
        Evidence::Unknown(Gap::VariantReplaced)
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h181_a_pulled_copy_and_a_found_copy_have_one_address_on_one_machine(pool: sqlx::PgPool) {
    copies::seed_library(&pool).await;
    for statement in [
        "INSERT INTO compute.variants (model_id, tag, format, quantisation, repository, revision)
         SELECT id, '8b', 'gguf', 'Q4_K_M', 'unsloth/Qwen3-8B-GGUF', repeat('c', 40)
         FROM compute.models WHERE name = 'qwen3'",
        "INSERT INTO compute.variant_files (model_id, tag, path, size_bytes, sha256)
         SELECT id, '8b', 'Qwen3-8B.gguf', 100, repeat('d', 64) FROM compute.models WHERE name = 'qwen3'",
    ] {
        sqlx::query(statement)
            .execute(&pool)
            .await
            .expect("a variant whose address is the name that Ollama shows");
    }
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    work.claim(&token, &model_claim(&json!([]))).await;
    model::hardware(&work).await;
    let pulled = copies::pull(&work, "qwen3:8b").await;
    let pulled = pulled["data"]["pullModel"]["id"].clone();
    finish(
        &work,
        &token,
        "model_pull",
        &copies::done(&pulled, "downloaded"),
    )
    .await;
    model_report(&work, &token, &state()).await;
    let used = use_found(&work, &key('a')).await;
    let found = used["data"]["useFoundModel"]["id"].clone();
    finish(&work, &token, "copy_adopt", &adopted(&found)).await;

    let listed = work
        .daemons
        .operate(
            "{ modelCopies { id address origin state place { id } } }",
            json!({}),
        )
        .await;
    assert_eq!(
        listed["data"]["modelCopies"],
        json!([
            { "id": pulled, "address": "qwen3:8b", "origin": "PULLED", "state": "DOWNLOADED", "place": { "id": PVE_01 } },
            { "id": found, "address": "qwen3:8b", "origin": "FOUND", "state": "DOWNLOADED", "place": { "id": PVE_01 } }
        ]),
        "gap: one machine has two copies at one address; only the copy ID tells them apart"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h181_an_add_under_a_name_that_is_an_alias_is_refused(pool: sqlx::PgPool) {
    let listings = Listings::default();
    add(&pool, &listings, "unsloth/Synthetic-A-GGUF", "synthetic").await;
    let mut conn = pool.acquire().await.expect("a connection");
    library::set_alias(&mut conn, "fast", "synthetic")
        .await
        .expect("the alias");
    let refused = library::read(
        &pool,
        &listings,
        &wanted("unsloth/Synthetic-B-GGUF", "fast"),
    )
    .await;
    assert!(matches!(refused, Err(Error::Validation(_))), "{refused:?}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h181_an_alias_set_between_the_read_and_the_save_of_an_add_splits_one_word(
    pool: sqlx::PgPool,
) {
    let _copy = super::super::validated_loaded_copy(&pool).await;
    let listings = Listings::default();
    let read = library::read(
        &pool,
        &listings,
        &wanted("unsloth/Synthetic-A-GGUF", "fast"),
    )
    .await
    .expect("no model and no alias has the name yet");
    let mut conn = pool.acquire().await.expect("a connection");
    library::set_alias(&mut conn, "fast", "qwen3")
        .await
        .expect("no model has the name yet");
    library::save(&mut conn, &read, start())
        .await
        .expect("the save does not check the aliases again");

    let hub = Daemons::served(&pool, start()).await;
    let endpoint = hub
        .operate(
            "{ libraryModel(name: \"fast\") { name aliases } }",
            json!({}),
        )
        .await;
    assert_eq!(
        endpoint["data"]["libraryModel"],
        json!({ "name": "fast", "aliases": [] }),
        "the endpoint read (H102) resolves the word to the new model"
    );
    let listed = catalogue(&hub).await;
    let entry = listed
        .as_array()
        .and_then(|all| all.iter().find(|entry| entry["id"] == "fast"))
        .expect("an entry for the word");
    assert_eq!(
        entry["anima"]["alias"], "qwen3",
        "gap: the catalogue offers the word as an alias of a model with a ready copy"
    );
    let key = credential(&hub).await;
    let routed = route(&hub, &key, "fast").await;
    assert_eq!(
        routed["code"], "no_validated_copy",
        "gap: a request for the word that the catalogue offers is refused"
    );
}
