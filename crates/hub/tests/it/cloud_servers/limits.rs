use serde_json::{Value, json};
use sqlx::PgPool;

use super::yard::{Yard, text};
use crate::link::control::code;

const LIMITS: &str = "mutation($id: ID!, $i: CloudAccountLimitsInput!) { \
    setCloudAccountLimits(id: $id, input: $i) { monthlyLimit mostServers currency } }";
const ACCOUNT: &str =
    "{ cloudAccounts { currency monthlyLimit mostServers monthlyCost unpricedServers } }";

/// Each server of the fake cloud costs 6.00 a month.
async fn limited(yard: &Yard, account: &str, limits: Value) -> Value {
    let variables = json!({ "id": account, "i": limits });
    yard.hub.post(Some(&yard.token), LIMITS, variables).await
}

async fn account(yard: &Yard) -> Value {
    let listed = yard.hub.post(Some(&yard.token), ACCOUNT, json!({})).await;
    listed["data"]["cloudAccounts"][0].clone()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_031_a_new_account_has_ten_servers_at_most_and_no_monthly_limit(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    yard.account().await;
    let account = account(&yard).await;
    assert_eq!(account["mostServers"], 10, "{account}");
    assert!(account["monthlyLimit"].is_null(), "{account}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_031_a_server_that_passes_the_monthly_limit_is_not_ordered(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.account().await;
    let set = limited(&yard, &id, json!({ "monthly": 12.0 })).await;
    let set = &set["data"]["setCloudAccountLimits"];
    assert_eq!(set["currency"], "EUR", "{set}");
    assert!(set["mostServers"].is_null(), "{set}");
    for name in ["web-1", "web-2"] {
        let made = yard.create(&yard.token, &id, name).await;
        assert!(made["errors"].is_null(), "{made}");
    }
    let refused = yard.create(&yard.token, &id, "web-3").await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    assert_eq!(yard.cloud.state().orders.len(), 2);
    let account = account(&yard).await;
    assert_eq!(account["monthlyCost"], 12.0, "{account}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_031_two_orders_at_the_same_time_do_not_pass_the_limit_together(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.account().await;
    limited(&yard, &id, json!({ "monthly": 6.0 })).await;
    let (one, other) = tokio::join!(
        yard.create(&yard.token, &id, "web-1"),
        yard.create(&yard.token, &id, "web-2"),
    );
    let refused = [&one, &other].map(|made| usize::from(!made["errors"].is_null()));
    assert_eq!(refused.iter().sum::<usize>(), 1, "{one} {other}");
    assert_eq!(yard.cloud.state().orders.len(), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_031_a_deleted_server_counts_until_its_hour_ends(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    limited(&yard, &account, json!({ "monthly": 6.0 })).await;
    let made = yard.create(&yard.token, &account, "web-1").await;
    let id = text(&made["data"]["createCloudServer"]["id"]);
    yard.later(5);
    yard.delete(&yard.token, &id, "web-1").await;
    let refused = yard.create(&yard.token, &account, "web-2").await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    yard.later(55);
    let made = yard.create(&yard.token, &account, "web-2").await;
    assert!(made["errors"].is_null(), "{made}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_031_the_number_of_servers_has_a_limit(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.account().await;
    limited(&yard, &id, json!({ "servers": 1 })).await;
    yard.create(&yard.token, &id, "web-1").await;
    let refused = yard.create(&yard.token, &id, "web-2").await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    for wrong in [json!({ "servers": 0 }), json!({ "monthly": 0.0 })] {
        let refused = limited(&yard, &id, wrong).await;
        assert_eq!(code(&refused), "VALIDATION", "{refused}");
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_031_with_a_monthly_limit_a_server_with_no_price_is_not_ordered(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.account().await;
    limited(&yard, &id, json!({ "monthly": 100.0 })).await;
    yard.cloud.state().hides_prices = true;
    let refused = yard.create(&yard.token, &id, "web-1").await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    limited(&yard, &id, json!({})).await;
    let made = yard.create(&yard.token, &id, "web-1").await;
    assert!(made["errors"].is_null(), "{made}");
    assert!(yard.servers().await[0]["monthly"].is_null());
    let account = account(&yard).await;
    assert_eq!(account["monthlyCost"], 0.0, "{account}");
    assert_eq!(account["unpricedServers"], 1, "{account}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_031_the_currency_does_not_change_under_a_monthly_limit(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.account().await;
    limited(&yard, &id, json!({ "monthly": 100.0 })).await;
    sqlx::query("update cloud_servers.accounts set currency = 'PLN'")
        .execute(&pool)
        .await
        .unwrap();
    let refused = yard.create(&yard.token, &id, "web-1").await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    assert_eq!(account(&yard).await["currency"], "PLN");
    limited(&yard, &id, json!({})).await;
    let made = yard.create(&yard.token, &id, "web-1").await;
    assert!(made["errors"].is_null(), "{made}");
    let account = account(&yard).await;
    assert_eq!(account["currency"], "EUR", "{account}");
    assert_eq!(account["monthlyCost"], 6.0, "{account}");
}
