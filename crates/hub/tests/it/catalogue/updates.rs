//! HOST-065, HOST-066, HOST-068 and HOST-057 through the hub's router (tasks H317 and H320): the
//! hub records the entry, its version and its recipe at install, offers the update that the
//! catalogue holds, hides it while a skip holds, and keeps an entry that left the catalogue.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{DEVICE, INSTALL, install, key, signed_in};
use crate::hub::Hub;

const APPLICATIONS: &str = "query($device: ID!) { catalogueApplications(deviceId: $device) { \
    applicationId entryId name version revision state deprecated { note } \
    update { version revision notes { version note } changes { file diff } } } }";
const SKIP: &str = "mutation($target: UpdateSkipTarget!, $skipped: String!) { \
    skipUpdate(target: $target, skipped: $skipped) { skipped } }";

async fn applications(hub: &Hub, token: &str) -> Value {
    let answer = hub
        .post(Some(token), APPLICATIONS, json!({ "device": DEVICE }))
        .await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["catalogueApplications"].clone()
}

/// The shipped `environment.example` of dawarich.
fn shipped_example() -> String {
    catalogue::shipped()
        .into_iter()
        .find(|recipe| recipe.folder == "dawarich")
        .and_then(|recipe| recipe.environment)
        .expect("dawarich has an example file")
}

async fn change(pool: &PgPool, statement: &str) {
    sqlx::query(statement).execute(pool).await.unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h317_h320_an_install_is_recorded_and_offered_the_update_of_the_catalogue(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let answer = hub
        .post(Some(&token), INSTALL, install("dawarich", DEVICE))
        .await;
    assert!(answer["errors"].is_null(), "{answer}");
    let listed = applications(&hub, &token).await;
    let one = &listed[0];
    assert_eq!(
        (&one["entryId"], &one["version"], &one["revision"]),
        (&json!("dawarich"), &json!("1.23.0"), &json!(1))
    );
    assert_eq!(one["state"], "UP_TO_DATE", "{listed}");
    assert!(one["update"].is_null() && one["deprecated"].is_null());

    let example: String = sqlx::query_scalar("select environment_example from catalogue.installs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        example,
        shipped_example(),
        "the example file, never the filled one"
    );
    assert!(example.contains("\nDATABASE_PASSWORD=\n"));

    change(
        &pool,
        "update catalogue.installs set version = '1.22.0', \
            compose = replace(compose, 'dawarich', 'dawarich-old'), \
            environment_example = replace(environment_example, 'TIME_ZONE=UTC', 'TIME_ZONE=CET')",
    )
    .await;
    let offered = applications(&hub, &token).await;
    let update = &offered[0]["update"];
    assert_eq!(offered[0]["state"], "UPDATE", "{offered}");
    assert_eq!(
        (&update["version"], &update["revision"]),
        (&json!("1.23.0"), &json!(1))
    );
    assert_eq!(update["notes"], json!([]), "no shipped entry has notes yet");
    let changes = update["changes"].as_array().expect("changes");
    let files: Vec<&Value> = changes.iter().map(|change| &change["file"]).collect();
    assert_eq!(
        files,
        [&json!("compose.yaml"), &json!("environment.example")]
    );
    let example_diff = changes[1]["diff"].as_str().unwrap_or_default();
    assert!(
        example_diff
            .starts_with("--- installed/environment.example\n+++ offered/environment.example\n")
    );
    assert!(
        example_diff.contains("\n-TIME_ZONE=CET\n+TIME_ZONE=UTC\n"),
        "{example_diff}"
    );
    let compose_diff = changes[0]["diff"].as_str().unwrap_or_default();
    assert!(compose_diff.contains("\n-") && compose_diff.contains("dawarich-old"));
    for line in offered.to_string().split("\\n") {
        for name in ["DATABASE_PASSWORD=", "SECRET_KEY_BASE="] {
            if let Some((_, value)) = line.split_once(name) {
                assert!(value.is_empty(), "a value of {name} reached the answer");
            }
        }
    }

    let target = json!({ "deviceId": DEVICE, "kind": "ENTRY_VERSION", "subject": "dawarich" });
    let skipped = hub
        .post(
            Some(&token),
            SKIP,
            json!({ "target": target, "skipped": "1.23.0" }),
        )
        .await;
    assert!(skipped["errors"].is_null(), "{skipped}");
    let hidden = applications(&hub, &token).await;
    assert_eq!(hidden[0]["state"], "SKIPPED", "{hidden}");
    assert_eq!(hidden[0]["update"]["version"], "1.23.0");

    change(
        &pool,
        "update catalogue.installs set entry_id = 'left-the-catalogue'",
    )
    .await;
    let left = applications(&hub, &token).await;
    assert_eq!(left[0]["state"], "LEFT_CATALOGUE", "{left}");
    assert!(left[0]["update"].is_null());
    assert_eq!(
        left[0]["name"], "Dawarich",
        "the record keeps the name of the install"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h317_a_read_key_reads_the_applications_and_an_unknown_device_is_not_found(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let read = key(&hub, &token, "READ").await;
    assert_eq!(applications(&hub, &read).await, json!([]));
    let unknown = json!({ "device": "0190a000-0000-7000-8002-0000000000ff" });
    let answer = hub.post(Some(&read), APPLICATIONS, unknown).await;
    assert_eq!(
        answer["errors"][0]["extensions"]["code"], "NOT_FOUND",
        "{answer}"
    );
    let answer = hub
        .post(None, APPLICATIONS, json!({ "device": DEVICE }))
        .await;
    assert_eq!(answer["errors"][0]["extensions"]["code"], "UNAUTHENTICATED");
}
