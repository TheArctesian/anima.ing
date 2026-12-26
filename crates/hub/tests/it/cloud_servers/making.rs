use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    cloud::{Fault, server},
    yard::{Yard, install_code, text},
};
use crate::link::control::{INVITE, code, written};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_a_new_server_becomes_a_device_and_goes_with_it(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.ordered().await;
    yard.round().await;
    assert_eq!(yard.servers().await[0]["state"], "CREATING");
    yard.cloud.runs();
    yard.round().await;
    assert_eq!(yard.servers().await[0]["state"], "JOINING");

    let order = yard.cloud.state().orders[0].clone();
    let code = install_code(&order);
    let rest = code.strip_prefix("anima-install.1.").unwrap();
    let (claim, invite) = rest.split_once('.').unwrap();
    assert_eq!(invite, INVITE);
    assert!(!written(&pool).await.contains(claim));
    yard.joins(claim).await;
    let joined = yard.servers().await[0].clone();
    assert_eq!(joined["state"], "JOINED", "{joined}");
    assert_eq!(joined["device"]["name"], "web-1", "{joined}");

    let gone = yard.delete(&yard.token, &id, "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert_eq!(yard.cloud.state().servers.len(), 0);
    assert_eq!(yard.servers().await.len(), 0);
    let revoked = |request: &Value| request["verb"] == "devices.revoke";
    assert!(yard.link.requests().iter().any(revoked));
    let devices: i64 = sqlx::query_scalar("select count(*) from devices.devices")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(devices, 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_an_order_with_no_answer_is_found_and_not_ordered_again(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    yard.cloud.state().fault = Some(Fault::LosesAnswer);
    let id = yard.ordered().await;
    yard.cloud.runs();
    yard.round().await;
    yard.round().await;
    assert_eq!(yard.servers().await[0]["state"], "JOINING");
    assert_eq!(yard.cloud.state().orders.len(), 1);
    let gone = yard.delete(&yard.token, &id, "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert_eq!(yard.cloud.state().servers.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_a_name_that_is_taken_or_not_a_host_name_orders_nothing(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let name = yard.create(&yard.token, &account, "Web 1").await;
    assert_eq!(code(&name), "VALIDATION", "{name}");
    yard.cloud.state().servers.push(server(7, "web-1"));
    let taken = yard.create(&yard.token, &account, "web-1").await;
    assert_eq!(code(&taken), "CONFLICT", "{taken}");
    yard.cloud.state().servers.clear();
    yard.joins_link();
    let on_link = yard.create(&yard.token, &account, "web-1").await;
    assert_eq!(code(&on_link), "CONFLICT", "{on_link}");
    assert_eq!(yard.cloud.state().orders.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_a_refused_order_gives_the_words_of_the_provider_and_leaves_nothing(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    yard.cloud.state().fault = Some(Fault::RefusesOrder);
    let refused = yard.create(&yard.token, &account, "web-1").await;
    let words = text(&refused["errors"][0]["message"]);
    assert!(words.contains("no such image"), "{words}");
    assert_eq!(yard.servers().await.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_a_server_that_does_not_join_in_time_failed_and_can_be_deleted(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.ordered().await;
    yard.cloud.runs();
    yard.round().await;
    yard.later(31);
    yard.round().await;
    let failed = yard.servers().await[0].clone();
    assert_eq!(failed["state"], "FAILED", "{failed}");
    assert!(text(&failed["fault"]).contains("30 minutes"), "{failed}");
    let gone = yard.delete(&yard.token, &id, "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert_eq!(yard.cloud.state().servers.len(), 0);
}

const AGAIN: &str = "mutation($i: ImportCloudServerInput!) { importCloudServer(input: $i) { \
    server { state takesInstall } install { code } } }";
const TIMES: &str = "{ cloudServers { state takesInstall createdAt providerId account { id } } }";

async fn listed(yard: &Yard) -> Value {
    let answer = yard.hub.post(Some(&yard.token), TIMES, json!({})).await;
    answer["data"]["cloudServers"][0].clone()
}

async fn again(yard: &Yard) -> Value {
    let server = listed(yard).await;
    let input = json!({ "account": server["account"]["id"], "server": server["providerId"] });
    let answer = yard
        .hub
        .post(Some(&yard.token), AGAIN, json!({ "i": input }));
    answer.await
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_a_server_that_did_not_join_joins_with_a_new_code(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    yard.ordered().await;
    let ordered = listed(&yard).await;
    yard.cloud.runs();
    yard.round().await;
    // The server can use its first code now, and a new one would end it.
    let refused = again(&yard).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    assert_eq!(listed(&yard).await["takesInstall"], false);
    yard.later(31);
    yard.round().await;
    assert_eq!(listed(&yard).await["takesInstall"], true);

    let given = again(&yard).await;
    assert!(given["errors"].is_null(), "{given}");
    let given = &given["data"]["importCloudServer"];
    assert_eq!(given["server"]["state"], "JOINING", "{given}");
    // A person who lost the code gets the next one.
    assert_eq!(given["server"]["takesInstall"], true, "{given}");
    yard.later(29);
    yard.round().await;
    let waits = listed(&yard).await;
    assert_eq!(waits["state"], "JOINING", "{waits}");
    // The billed hours count from the order.
    assert_eq!(waits["createdAt"], ordered["createdAt"], "{waits}");
    yard.later(2);
    yard.round().await;
    assert_eq!(listed(&yard).await["state"], "FAILED");

    let given = again(&yard).await;
    let given = text(&given["data"]["importCloudServer"]["install"]["code"]);
    yard.joins(given.split('.').nth(2).unwrap()).await;
    let joined = yard.servers().await[0].clone();
    assert_eq!(joined["state"], "JOINED", "{joined}");
    assert_eq!(joined["device"]["name"], "web-1", "{joined}");
    assert_eq!(yard.cloud.state().orders.len(), 1);
    assert_eq!(listed(&yard).await["takesInstall"], false);
}
