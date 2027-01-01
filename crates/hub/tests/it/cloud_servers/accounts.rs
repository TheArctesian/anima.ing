use anima_hub::fleet::events::process_log;
use serde_json::json;
use sqlx::PgPool;

use super::{
    cloud::{Fault, TOKEN},
    yard::Yard,
};
use crate::{
    link::control::{code, written},
    logs::Capture,
};

const ACCOUNTS: &str = "{ cloudAccounts { id label state fault } }";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_an_account_is_checked_and_its_token_is_only_in_the_vault(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("debug", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();
    let yard = Yard::new(&pool).await;

    let wrong = yard.connect(&yard.token, "wrong-fake-token").await;
    assert_eq!(code(&wrong), "VALIDATION", "{wrong}");
    let connected = yard.connect(&yard.token, TOKEN).await;
    let account = &connected["data"]["connectCloudAccount"];
    assert_eq!(account["label"], "Hetzner Cloud", "{connected}");
    let twice = yard.connect(&yard.token, TOKEN).await;
    assert_eq!(code(&twice), "CONFLICT", "{twice}");

    let rows: String = sqlx::query_scalar(
        "select (select string_agg(a::text, ' ') from cloud_servers.accounts a) \
         || (select string_agg(s::text, ' ') from credentials.source_secrets s)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    for text in [rows, written(&pool).await, capture.text()] {
        assert!(!text.contains(TOKEN), "{text}");
        assert!(!text.contains("wrong-fake-token"), "{text}");
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_036_a_pasted_text_connects_and_a_text_with_no_token_names_the_field_only(
    pool: PgPool,
) {
    let yard = Yard::new(&pool).await;
    let empty = yard.paste("Copied to-the-clipboard").await;
    assert_eq!(code(&empty), "VALIDATION", "{empty}");
    assert!(!empty.to_string().contains("clipboard"), "{empty}");
    let connected = yard.paste(&format!("API token\n{TOKEN}\n")).await;
    let account = &connected["data"]["connectCloudAccount"];
    assert_eq!(account["state"], "CONNECTED", "{connected}");
    assert!(!written(&pool).await.contains(TOKEN));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_an_account_that_the_provider_refuses_says_so_until_new_credentials(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let options = "query($a: ID!) { cloudAccountOptions(account: $a) { currency } }";
    let ask = json!({ "a": account });
    yard.cloud.state().fault = Some(Fault::SignedOut);
    yard.hub.post(Some(&yard.token), options, ask.clone()).await;
    let listed = yard.hub.post(Some(&yard.token), ACCOUNTS, json!({})).await;
    assert_eq!(listed["data"]["cloudAccounts"][0]["state"], "FAILING");

    yard.cloud.state().fault = None;
    let offer = yard.hub.post(Some(&yard.token), options, ask).await;
    assert_eq!(offer["data"]["cloudAccountOptions"]["currency"], "EUR");
    let listed = yard.hub.post(Some(&yard.token), ACCOUNTS, json!({})).await;
    assert_eq!(listed["data"]["cloudAccounts"][0]["state"], "CONNECTED");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_to_disconnect_forgets_the_credentials_and_deletes_no_server(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    yard.ordered().await;
    let listed = yard.hub.post(Some(&yard.token), ACCOUNTS, json!({})).await;
    let id = &listed["data"]["cloudAccounts"][0]["id"];
    let query = "mutation($id: ID!) { disconnectCloudAccount(id: $id) }";
    let gone = yard
        .hub
        .post(Some(&yard.token), query, json!({ "id": id }))
        .await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert_eq!(yard.servers().await.len(), 0);
    assert_eq!(yard.cloud.state().servers.len(), 1);
    let secrets: i64 = sqlx::query_scalar("select count(*) from credentials.source_secrets")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(secrets, 0);
}
