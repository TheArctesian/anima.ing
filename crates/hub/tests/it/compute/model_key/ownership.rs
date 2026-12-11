//! Model-key ownership and the generic operational-key API.

use serde_json::{Value, json};
use sqlx::{
    PgPool, Postgres,
    testing::{TestArgs, TestSupport},
};

use super::{REVEAL, REVOKE, ROTATE, SHOW, revealed, signed_in};

const GENERIC_CREATE: &str = "mutation($input: CreateOperationalKeyInput!) {
    createOperationalKey(input: $input) { name }
}";

fn reserved_name(answer: &Value) -> bool {
    let extensions = &answer["errors"][0]["extensions"];
    extensions["code"] == "VALIDATION"
        && extensions["fields"][0]["field"] == "name"
        && extensions["fields"][0]["message"]
            .as_str()
            .is_some_and(|message| message.contains("anima model key"))
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn l1_9_only_the_hub_can_create_the_model_key(pool: PgPool) {
    let (hub, login) = signed_in(&pool).await;
    let input = json!({
        "name": "model-key", "provider": "Fixture provider", "purpose": "Fixture",
        "value": "synthetic-input",
    });
    let answer = hub
        .post(Some(&login), GENERIC_CREATE, json!({ "input": input }))
        .await;
    assert!(
        reserved_name(&answer),
        "the generic create must refuse the name"
    );
    let shown = hub.post(Some(&login), SHOW, json!({})).await;
    assert_eq!(shown["data"], json!({ "modelKey": null }));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn l1_9_generic_mutations_cannot_change_the_model_key(pool: PgPool) {
    let (hub, login) = signed_in(&pool).await;
    hub.post(Some(&login), ROTATE, json!({})).await;
    hub.post(Some(&login), ROTATE, json!({})).await;
    let read = "{ modelKey { version previousEndsAt }
        operationalKeys { name provider }
        operationalKey(name: \"model-key\") { name provider activeVersion consumers { deviceId } }
    }";
    let before = hub.post(Some(&login), read, json!({})).await;
    assert_eq!(before["data"]["modelKey"]["version"], 2);
    assert_eq!(before["data"]["operationalKeys"][0]["name"], "model-key");
    assert_eq!(before["data"]["operationalKey"]["consumers"], json!([]));
    let changes = [
        (
            "update",
            "updateOperationalKey(name: $name, input: { provider: \"Fixture\", purpose: \"Fixture\", instructions: \"\" }) { name }",
        ),
        (
            "rotate",
            "rotateOperationalKey(name: $name, value: \"synthetic-input\", rotatedAtProvider: false) { endedVersion }",
        ),
        (
            "grant",
            "grantOperationalKey(name: $name, device: \"0190a000-0000-7000-8002-000000000001\", workload: \"fixture\") { name }",
        ),
        (
            "ungrant",
            "ungrantOperationalKey(name: $name, device: \"0190a000-0000-7000-8002-000000000001\", workload: \"fixture\") { name }",
        ),
        (
            "revoke",
            "revokeOperationalKey(name: $name) { endedVersion }",
        ),
        (
            "remove",
            "removeOperationalKey(name: $name) { endedVersion }",
        ),
    ];
    let mut allowed = Vec::new();
    for (label, field) in changes {
        let query = format!("mutation($name: String!) {{ {field} }}");
        let answer = hub
            .post(Some(&login), &query, json!({ "name": "model-key" }))
            .await;
        if !reserved_name(&answer) {
            allowed.push(label);
        }
    }
    assert!(
        allowed.is_empty(),
        "missing reserved-name refusal: {allowed:?}"
    );
    assert_eq!(hub.post(Some(&login), read, json!({})).await, before);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn l1_9_a_legacy_operational_key_stays_ordinary_with_the_reserved_name(pool: PgPool) {
    let (hub, login) = signed_in(&pool).await;
    let input = json!({
        "name": "legacy-fixture", "provider": "Fixture", "purpose": "Fixture",
        "value": "synthetic-input",
    });
    let made = hub
        .post(Some(&login), GENERIC_CREATE, json!({ "input": input }))
        .await;
    assert_eq!(
        made["data"]["createOperationalKey"]["name"],
        "legacy-fixture"
    );
    // Before L1-9 the generic create allowed this name.
    sqlx::query(
        "UPDATE credentials.operational_keys SET name = 'model-key' WHERE name = 'legacy-fixture'",
    )
    .execute(&pool)
    .await
    .unwrap();
    for dedicated in [SHOW, REVEAL, ROTATE, REVOKE] {
        let answer = hub.post(Some(&login), dedicated, json!({})).await;
        assert_eq!(answer["errors"][0]["extensions"]["code"], "CONFLICT");
        assert!(
            answer["data"]
                .as_object()
                .is_none_or(|data| data.values().all(Value::is_null))
        );
    }

    let revoke = "mutation { revokeOperationalKey(name: \"model-key\") { endedVersion } }";
    let revoked = hub.post(Some(&login), revoke, json!({})).await;
    assert_eq!(revoked["data"]["revokeOperationalKey"]["endedVersion"], 1);
    let remove = "mutation { removeOperationalKey(name: \"model-key\") { key { name } } }";
    let removed = hub.post(Some(&login), remove, json!({})).await;
    assert_eq!(
        removed["data"]["removeOperationalKey"]["key"]["name"],
        "model-key"
    );
    let refused = hub.post(Some(&login), ROTATE, json!({})).await;
    assert_eq!(refused["errors"][0]["extensions"]["code"], "CONFLICT");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn l1_9_two_hubs_make_and_change_their_model_keys_independently(first_pool: PgPool) {
    let context = Postgres::test_context(&TestArgs::new(concat!(
        module_path!(),
        "::l1_9_two_hubs_make_and_change_their_model_keys_independently::second"
    )))
    .await
    .unwrap();
    let second_pool = context
        .pool_opts
        .connect_with(context.connect_opts)
        .await
        .unwrap();
    anima_hub::MIGRATIONS.run(&second_pool).await.unwrap();

    let (first, first_login) = signed_in(&first_pool).await;
    let (second, second_login) = signed_in(&second_pool).await;
    let (first_version, first_value) = revealed(&first, &first_login).await;
    let (second_version, second_value) = revealed(&second, &second_login).await;
    assert_eq!((first_version, second_version), (1, 1));
    assert!(
        first_value != second_value,
        "the hubs share no generated key value"
    );

    let rotated = first.post(Some(&first_login), ROTATE, json!({})).await;
    assert_eq!(rotated["data"]["rotateModelKey"]["version"], 2);
    let (version, value) = revealed(&second, &second_login).await;
    assert_eq!(version, 1);
    assert!(
        value == second_value,
        "one hub did not change the other's key"
    );
    let foreign = second.post(Some(&first_login), REVEAL, json!({})).await;
    assert_eq!(
        foreign["errors"][0]["extensions"]["code"],
        "UNAUTHENTICATED"
    );

    drop(second);
    second_pool.close().await;
    Postgres::cleanup_test(&context.db_name).await.unwrap();
}
