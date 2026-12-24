//! A name or an address that a different computer of the hub has.

use serde_json::Value;
use sqlx::PgPool;

use super::{
    super::{cloud::SECOND_TOKEN, yard::text},
    *,
};

/// A server of the list whose install line was not run in time, and its ID.
async fn lapsed(yard: &Yard, account: &str) -> String {
    import(yard, &yard.token, account).await;
    yard.later(31);
    yard.round().await;
    let failed = yard.servers().await[0].clone();
    assert_eq!(failed["state"], "FAILED", "{failed}");
    text(&failed["id"])
}

fn revoked(yard: &Yard) -> bool {
    (yard.link.requests().iter()).any(|request| request["verb"] == "devices.revoke")
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_another_computer_with_the_name_is_not_taken_and_not_revoked(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    let id = lapsed(&yard, &account).await;
    yard.joins_link();
    device(&pool, "web-1", "fd41:4e49:4d41::7", None).await;
    let refused = import(&yard, &yard.token, &account).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    let words = text(&refused["errors"][0]["message"]);
    assert!(words.contains("out of the list"), "{words}");
    yard.round().await;
    let kept = yard.servers().await[0].clone();
    assert_eq!(kept["state"], "FAILED", "{kept}");

    let gone = yard.delete(&yard.token, &id, "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert_eq!(yard.cloud.state().servers.len(), 0);
    assert!(!revoked(&yard));
    assert_eq!(devices_named(&pool, "web-1").await, 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_deleted_import_that_joined_leaves_the_link(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    let claim = claim(&import(&yard, &yard.token, &account).await);
    yard.joins(&claim).await;
    let id = text(&yard.servers().await[0]["id"]);
    let gone = yard.delete(&yard.token, &id, "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert!(revoked(&yard));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_new_server_with_the_address_of_an_old_one_is_not_its_device(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    device(&pool, "old-web", "192.0.2.7", None).await;
    import(&yard, &yard.token, &account).await;
    assert_eq!(yard.servers().await[0]["device"]["name"], "old-web");
    // The provider gives the address to the next server.
    yard.cloud.state().servers = vec![server(8, "Web 2")];
    let listed = found(&yard, &yard.token, &account).await;
    assert!(listed[0]["device"].is_null(), "{listed:?}");
    let imported = import_id(&yard, &yard.token, (&account, "8")).await;
    let imported = &imported["data"]["importCloudServer"];
    assert_eq!(imported["server"]["state"], "JOINING", "{imported}");
    assert!(!imported["install"].is_null(), "{imported}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_server_that_became_a_device_by_another_way_gets_no_new_code(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    lapsed(&yard, &account).await;
    device(&pool, "own-name", "10.0.0.5", Some("192.0.2.7/24")).await;
    let imported = import(&yard, &yard.token, &account).await;
    let imported = &imported["data"]["importCloudServer"];
    assert!(imported["install"].is_null(), "{imported}");
    assert_eq!(imported["server"]["state"], "JOINED", "{imported}");
    let server: Value = yard.servers().await[0].clone();
    assert_eq!(server["device"]["name"], "own-name", "{server}");
    assert!(server["fault"].is_null(), "{server}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_phone_on_the_link_with_the_name_stays_there(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    let id = lapsed(&yard, &account).await;
    // On the link, and not in Devices.
    yard.joins_link();
    let gone = yard.delete(&yard.token, &id, "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert!(!revoked(&yard));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_server_in_two_accounts_is_the_same_device(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    device(&pool, "old-web", "192.0.2.7", None).await;
    import(&yard, &yard.token, &account).await;
    let second = yard.connect(&yard.token, SECOND_TOKEN).await;
    let second = text(&second["data"]["connectCloudAccount"]["id"]);
    let listed = found(&yard, &yard.token, &second).await;
    assert_eq!(listed[0]["device"]["name"], "old-web", "{listed:?}");
}

/// Another computer joins as `web-1` with the code that "Add device" gives.
async fn other_joins(yard: &Yard) {
    let query = "mutation { createComputerInstall(name: \"web-1\") { claim } }";
    let made = yard.hub.post(Some(&yard.token), query, json!({})).await;
    yard.joins(&text(&made["data"]["createComputerInstall"]["claim"]))
        .await;
    assert_eq!(yard.servers().await[0]["device"], Value::Null);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_another_computer_does_not_complete_a_waiting_import(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    import(&yard, &yard.token, &account).await;
    other_joins(&yard).await;
    let waits = yard.servers().await[0].clone();
    assert_eq!(waits["state"], "JOINING", "{waits}");
    let gone = yard.delete(&yard.token, &text(&waits["id"]), "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert!(!revoked(&yard));
    assert_eq!(devices_named(&pool, "web-1").await, 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_another_computer_does_not_complete_an_order(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.ordered().await;
    yard.cloud.runs();
    yard.round().await;
    other_joins(&yard).await;
    let gone = yard.delete(&yard.token, &id, "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert!(!revoked(&yard));
    assert_eq!(devices_named(&pool, "web-1").await, 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_server_that_used_the_first_code_joins_after_a_second_code(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    let first = claim(&import(&yard, &yard.token, &account).await);
    yard.enrols(&first).await;
    // The check of the name for the second code was before the server was on the link.
    yard.leaves_link();
    let second = claim(&import(&yard, &yard.token, &account).await);
    assert_ne!(first, second);
    yard.round().await;
    let joined = yard.servers().await[0].clone();
    assert_eq!(joined["state"], "JOINED", "{joined}");
    assert_eq!(joined["device"]["name"], "web-1", "{joined}");
}
