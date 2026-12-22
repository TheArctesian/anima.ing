use std::io::Read as _;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    cloud::{Fault, server},
    yard::{Yard, text},
};
use crate::link::control::{INVITE, code, written};

const CLAIM: &str = "mutation($c: String!) { \
    claimComputerEnrolment(claim: $c, os: LINUX) { code } }";

/// The install code that the server finds at its first boot.
fn install_code(order: &Value) -> String {
    let form = order["user_data"].as_str().unwrap();
    let file = form.split("- path: ").nth(2).unwrap();
    assert!(file.starts_with("/root/anima-install-code"), "{file}");
    let content = file.split("content: ").nth(1).unwrap().lines().next();
    let packed = STANDARD.decode(content.unwrap()).unwrap();
    let mut code = String::new();
    flate2::read::GzDecoder::new(&packed[..])
        .read_to_string(&mut code)
        .unwrap();
    code.trim().to_owned()
}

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
    yard.joins_link();
    let computer = yard.hub.from("[fd41:4e49:4d41::7]");
    let enrolled = computer.post(None, CLAIM, json!({ "c": claim })).await;
    assert!(enrolled["errors"].is_null(), "{enrolled}");
    yard.round().await;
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
