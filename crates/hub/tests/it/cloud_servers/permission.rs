use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;

use super::{
    cloud::TOKEN,
    several::{create, input, plan},
    yard::{Yard, text},
};
use crate::{hub::start, link::control::code};

pub async fn key(yard: &Yard, permissions: &[&str]) -> String {
    let query = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
    let input = json!({
        "name": format!("agent-{}", permissions.len()), "scope": "WRITE", "madeFor": "USER",
        "permissions": permissions, "expiresAt": start() + TimeDelta::days(30),
    });
    let made = yard
        .hub
        .post(Some(&yard.token), query, json!({ "input": input }))
        .await;
    assert!(made["errors"].is_null(), "{made}");
    text(&made["data"]["createApiKey"]["secret"])
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_an_agent_key_makes_and_deletes_servers_only_with_the_permission(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let plain = key(&yard, &[]).await;
    let refused = yard.create(&plain, &account, "web-1").await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    assert_eq!(yard.cloud.state().orders.len(), 0);

    let agent = key(&yard, &["CLOUD_SERVERS"]).await;
    let made = yard.create(&agent, &account, "web-1").await;
    assert!(made["errors"].is_null(), "{made}");
    let id = text(&made["data"]["createCloudServer"]["id"]);
    let refused = yard.delete(&plain, &id, "web-1").await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let gone = yard.delete(&agent, &id, "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert_eq!(yard.cloud.state().servers.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_034_a_key_orders_several_servers_only_with_the_permission(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let plan = plan(&yard, &account, 2).await;
    let plain = key(&yard, &[]).await;
    for query in [
        "mutation($i: CreateCloudServersInput!) { createCloudServers(input: $i) { id } }",
        "mutation($i: CreateCloudServersInput!) { retryCloudServers(order: \"x\") { id } }",
    ] {
        let variables = json!({ "i": input(&account, &plan) });
        let refused = yard.hub.post(Some(&plain), query, variables).await;
        assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    }
    let agent = key(&yard, &["CLOUD_SERVERS"]).await;
    let made = create(&yard, &agent, input(&account, &plan)).await;
    assert!(made["errors"].is_null(), "{made}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn d_23_an_agent_key_changes_no_account_and_no_end(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let agent = key(&yard, &["CLOUD_SERVERS"]).await;
    let refused = yard.connect(&agent, TOKEN).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let query = "mutation($id: ID!) { disconnectCloudAccount(id: $id) }";
    let refused = yard
        .hub
        .post(Some(&agent), query, json!({ "id": account }))
        .await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let query = "mutation($id: ID!) { setCloudAccountLimits(id: $id, input: {}) { id } }";
    let refused = yard
        .hub
        .post(Some(&agent), query, json!({ "id": account }))
        .await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let made = yard.create(&agent, &account, "web-1").await;
    let id = text(&made["data"]["createCloudServer"]["id"]);
    let query = "mutation($id: ID!) { forgetCloudServer(id: $id) }";
    let refused = yard
        .hub
        .post(Some(&agent), query, json!({ "id": id }))
        .await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let query = "mutation($id: ID!) { setCloudServerEnd(id: $id, input: {}) { id } }";
    let refused = yard
        .hub
        .post(Some(&agent), query, json!({ "id": id }))
        .await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
}
