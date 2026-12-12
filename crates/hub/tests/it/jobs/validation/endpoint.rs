//! H102 uses the ordinary read schema without entering the local model-address credential schema.

use chrono::TimeDelta;
use serde_json::json;

use super::{PVE_01, validated_loaded_copy};
use crate::{daemon::harness::Daemons, hub::start};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h102_read_key_sees_the_library_alias_and_device_catalogue_without_listener_authority(
    pool: sqlx::PgPool,
) {
    let _copy = validated_loaded_copy(&pool).await;
    sqlx::query(
        "INSERT INTO compute.aliases (alias, model_id)
         SELECT 'fixture-coder', id FROM compute.models WHERE name = 'qwen3'",
    )
    .execute(&pool)
    .await
    .expect("the fixture alias");
    let hub = Daemons::served(&pool, start()).await;
    let key = hub.operate(
        "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }",
        json!({"input":{"name":"H102 catalogue fixture","scope":"READ","madeFor":"USER","expiresAt":start() + TimeDelta::days(1)}}),
    ).await;
    let key = key["data"]["createApiKey"]["secret"]
        .as_str()
        .expect("the fixture read key");
    hub.clock.advance(TimeDelta::seconds(61));
    let answer = hub
        .graphql(
            Some(key),
            "query($device: ID!, $target: String!) {
          device(id: $device) { id name os }
          libraryModel(name: $target) { name aliases variants { tag address } }
          modelAddressModels { id anima { alias variants { tag copies { node { id } load } } } }
        }",
            json!({ "device": PVE_01, "target": "fixture-coder" }),
        )
        .await;
    assert!(answer["errors"].is_null(), "{answer}");
    assert_eq!(answer["data"]["device"]["id"], PVE_01);
    let model = &answer["data"]["libraryModel"];
    assert_eq!(model["name"], "qwen3");
    assert_eq!(model["aliases"], json!(["fixture-coder"]));
    let catalogue = &answer["data"]["modelAddressModels"];
    assert_eq!(
        catalogue[0]["anima"],
        json!({ "alias": "qwen3", "variants": [] })
    );
    assert_eq!(
        catalogue[1]["anima"]["variants"][0]["copies"],
        json!([{ "node": { "id": PVE_01 }, "load": "ready" }]),
        "catalogue load observation is not an authenticated listener or freshness check"
    );
}
