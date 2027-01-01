use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    cloud::{Fault, server},
    yard::{Yard, text},
};
use crate::link::control::code;

const PLAN: &str = "query($i: CloudServersPlanInput!) { cloudServersPlan(input: $i) { \
    order names monthlyEach monthly refusal account { currency monthlyLimit } } }";
const CREATE: &str = "mutation($i: CreateCloudServersInput!) { createCloudServers(input: $i) { \
    id monthly lines { name state fault server { id state monthly deleteAt } } } }";
const ORDER: &str = "query($id: ID!) { cloudServersOrder(id: $id) { \
    lines { name state fault server { id state } } } }";
const RETRY: &str = "mutation($id: ID!) { retryCloudServers(order: $id) { \
    lines { name state fault } } }";
const LIMITS: &str = "mutation($id: ID!, $i: CloudAccountLimitsInput!) { \
    setCloudAccountLimits(id: $id, input: $i) { id } }";

pub async fn plan(yard: &Yard, account: &str, count: usize) -> Value {
    let input = json!({
        "account": account, "name": "web", "count": count, "location": "fsn1", "type": "cx23",
    });
    let answer = (yard.hub).post(Some(&yard.token), PLAN, json!({ "i": input }));
    let answer = answer.await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["cloudServersPlan"].clone()
}

/// The order of a plan as the person confirms it.
pub fn input(account: &str, plan: &Value) -> Value {
    json!({
        "order": plan["order"], "account": account, "names": plan["names"],
        "location": "fsn1", "type": "cx23", "image": "ubuntu-24.04", "monthly": plan["monthly"],
    })
}

pub async fn create(yard: &Yard, token: &str, input: Value) -> Value {
    yard.hub
        .post(Some(token), CREATE, json!({ "i": input }))
        .await
}

async fn retry(yard: &Yard, order: &Value) -> Value {
    let retried = (yard.hub).post(Some(&yard.token), RETRY, json!({ "id": order }));
    retried.await
}

async fn limit(yard: &Yard, account: &str, limits: Value) {
    let variables = json!({ "id": account, "i": limits });
    let set = yard.hub.post(Some(&yard.token), LIMITS, variables).await;
    assert!(set["errors"].is_null(), "{set}");
}

async fn lines(yard: &Yard, order: &Value) -> Vec<Value> {
    let found = (yard.hub).post(Some(&yard.token), ORDER, json!({ "id": order }));
    let found = found.await;
    let lines = found["data"]["cloudServersOrder"]["lines"].as_array();
    lines.unwrap_or_else(|| panic!("{found}")).clone()
}

fn states(lines: &[Value]) -> Vec<&str> {
    lines
        .iter()
        .map(|line| line["state"].as_str().unwrap())
        .collect()
}

/// The names of the orders that the provider took.
fn sent(yard: &Yard) -> Vec<String> {
    let state = yard.cloud.state();
    state.orders.iter().map(|one| text(&one["name"])).collect()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_034_one_order_makes_several_servers_and_the_same_order_makes_no_more(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    yard.cloud.state().servers.push(server(7, "web-2"));
    let plan = plan(&yard, &account, 3).await;
    assert_eq!(plan["names"], json!(["web-1", "web-3", "web-4"]), "{plan}");
    assert_eq!(plan["monthlyEach"], 6.0, "{plan}");
    assert_eq!(plan["monthly"], 18.0, "{plan}");
    assert!(plan["refusal"].is_null(), "{plan}");
    assert!(plan["account"]["monthlyLimit"].is_null(), "{plan}");

    let made = create(&yard, &yard.token, input(&account, &plan)).await;
    let order = &made["data"]["createCloudServers"];
    let waiting = order["lines"].as_array().unwrap();
    assert_eq!(states(waiting), ["WAITING"; 3], "{made}");
    assert_eq!(sent(&yard).len(), 0);
    yard.round().await;
    yard.round().await;
    assert_eq!(states(&lines(&yard, &plan["order"]).await), ["ORDERED"; 3]);

    let again = create(&yard, &yard.token, input(&account, &plan)).await;
    assert_eq!(again["data"]["createCloudServers"]["id"], plan["order"]);
    retry(&yard, &plan["order"]).await;
    yard.round().await;
    assert_eq!(sent(&yard), ["web-1", "web-3", "web-4"]);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_034_a_retry_orders_only_the_server_that_was_refused(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let plan = plan(&yard, &account, 3).await;
    yard.cloud.state().refuses = Some("web-2");
    create(&yard, &yard.token, input(&account, &plan)).await;
    yard.round().await;
    let made = lines(&yard, &plan["order"]).await;
    assert_eq!(states(&made), ["ORDERED", "REFUSED", "ORDERED"]);
    assert!(text(&made[1]["fault"]).contains("server limit reached"));
    assert_eq!(yard.servers().await.len(), 2);

    yard.cloud.state().refuses = None;
    let retried = retry(&yard, &plan["order"]).await;
    let line = &retried["data"]["retryCloudServers"]["lines"][1];
    assert_eq!(line["state"], "WAITING", "{retried}");
    yard.round().await;
    assert_eq!(states(&lines(&yard, &plan["order"]).await), ["ORDERED"; 3]);
    assert_eq!(sent(&yard), ["web-1", "web-3", "web-2"]);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_034_an_order_with_no_answer_stops_the_rest_and_is_not_sent_again(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let plan = plan(&yard, &account, 3).await;
    yard.cloud.state().fault = Some(Fault::LosesAnswer);
    create(&yard, &yard.token, input(&account, &plan)).await;
    yard.round().await;
    let made = lines(&yard, &plan["order"]).await;
    assert_eq!(states(&made), ["ORDERED", "REFUSED", "REFUSED"]);

    yard.cloud.state().fault = None;
    retry(&yard, &plan["order"]).await;
    yard.round().await;
    yard.cloud.runs();
    yard.round().await;
    assert_eq!(sent(&yard), ["web-1", "web-2", "web-3"]);
    let made = lines(&yard, &plan["order"]).await;
    assert!(made.iter().all(|line| line["server"]["state"] == "JOINING"));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_034_an_order_that_passes_a_limit_makes_no_server_at_all(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    for limits in [json!({ "servers": 2 }), json!({ "monthly": 12.0 })] {
        limit(&yard, &account, limits).await;
        let three = plan(&yard, &account, 3).await;
        assert!(three["refusal"].is_string(), "{three}");
        let refused = create(&yard, &yard.token, input(&account, &three)).await;
        assert_eq!(code(&refused), "CONFLICT", "{refused}");
        yard.round().await;
        assert_eq!(sent(&yard).len(), 0);
        assert_eq!(yard.servers().await.len(), 0);
    }
    let two = plan(&yard, &account, 2).await;
    assert!(two["refusal"].is_null(), "{two}");
    create(&yard, &yard.token, input(&account, &two)).await;
    // A single order counts the servers that wait.
    let single = yard.create(&yard.token, &account, "db").await;
    assert_eq!(code(&single), "CONFLICT", "{single}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_034_only_the_total_that_the_person_confirmed_is_ordered(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let priced = plan(&yard, &account, 2).await;
    for monthly in [json!(6.0), Value::Null] {
        let mut wrong = input(&account, &priced);
        wrong["monthly"] = monthly;
        let refused = create(&yard, &yard.token, wrong).await;
        assert_eq!(code(&refused), "CONFLICT", "{refused}");
    }
    yard.cloud.state().hides_prices = true;
    let refused = create(&yard, &yard.token, input(&account, &priced)).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    let unpriced = plan(&yard, &account, 2).await;
    assert!(unpriced["monthly"].is_null(), "{unpriced}");
    let made = create(&yard, &yard.token, input(&account, &unpriced)).await;
    assert!(made["errors"].is_null(), "{made}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_034_a_plan_is_for_one_order_of_the_next_hour(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let first = plan(&yard, &account, 2).await;
    create(&yard, &yard.token, input(&account, &first)).await;
    let mut other = input(&account, &first);
    other["names"] = json!(["db-1", "db-2"]);
    let refused = create(&yard, &yard.token, other).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");

    let old = plan(&yard, &account, 2).await;
    yard.later(61);
    let refused = create(&yard, &yard.token, input(&account, &old)).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    // The order that is there can be asked for at any time.
    let same = create(&yard, &yard.token, input(&account, &first)).await;
    assert!(same["errors"].is_null(), "{same}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_034_a_server_that_is_deleted_while_it_waits_is_never_ordered(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let plan = plan(&yard, &account, 2).await;
    let made = create(&yard, &yard.token, input(&account, &plan)).await;
    let first = &made["data"]["createCloudServers"]["lines"][0]["server"]["id"];
    let gone = yard.delete(&yard.token, &text(first), "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    yard.round().await;
    retry(&yard, &plan["order"]).await;
    yard.round().await;
    assert_eq!(sent(&yard), ["web-2"]);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_034_the_hub_makes_ten_servers_in_a_minute_at_most(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    limit(&yard, &account, json!({})).await;
    let ten = plan(&yard, &account, 10).await;
    let made = create(&yard, &yard.token, input(&account, &ten)).await;
    assert!(made["errors"].is_null(), "{made}");
    let more = plan(&yard, &account, 1).await;
    assert!(more["refusal"].is_string(), "{more}");
    let refused = create(&yard, &yard.token, input(&account, &more)).await;
    assert_eq!(code(&refused), "UNAVAILABLE", "{refused}");
    yard.later(2);
    let made = create(&yard, &yard.token, input(&account, &more)).await;
    assert!(made["errors"].is_null(), "{made}");
}
