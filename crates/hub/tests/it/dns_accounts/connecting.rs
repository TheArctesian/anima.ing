use anima_hub::fleet::events::process_log;
use axum::{body::Body, http::Request};
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    cloudflare::{Fault, SECOND_TOKEN, TOKEN},
    yard::{Yard, paperless, text},
};
use crate::{
    hub::start,
    link::control::{code, written},
    logs::Capture,
};

const DOMAINS: &str = "query($a: ID!) { dnsDomains(account: $a) { id name state owner } }";
const ACCOUNTS: &str = "{ dnsAccounts { id label fault } }";

async fn key(yard: &Yard, permissions: &[&str]) -> String {
    let query = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
    let input = json!({
        "name": format!("agent-{}", permissions.len()), "scope": "WRITE", "madeFor": "USER",
        "permissions": permissions, "expiresAt": start() + TimeDelta::days(30),
    });
    let made = yard.ask(query, json!({ "input": input })).await;
    text(&made["data"]["createApiKey"]["secret"])
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_one_token_shows_every_domain_and_is_only_in_the_vault(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("debug", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();
    let yard = Yard::new(&pool).await;
    yard.cloudflare.state().more_domains = 60;

    let wrong = "cfut_a-wrong-fake-token-of-a-test";
    let refused = yard.connect(&yard.token, wrong).await;
    assert_eq!(code(&refused), "VALIDATION", "{refused}");
    let connected = yard.connect(&yard.token, TOKEN).await;
    let account = &connected["data"]["connectDnsAccount"];
    assert_eq!(account["label"], "Home account", "{connected}");
    let twice = yard.connect(&yard.token, TOKEN).await;
    assert_eq!(code(&twice), "CONFLICT", "{twice}");

    let listed = yard.ask(DOMAINS, json!({ "a": account["id"] })).await;
    let domains = listed["data"]["dnsDomains"].as_array().unwrap().clone();
    assert_eq!(domains.len(), 62);
    let of = |name: &str| domains.iter().find(|one| one["name"] == name).unwrap();
    assert_eq!(of("example.com")["state"], "ACTIVE");
    assert_eq!(of("example.net")["state"], "PENDING");

    let made = yard.prepared(&text(&account["id"]), paperless()).await;
    yard.approved(&made).await;
    let rows: String = sqlx::query_scalar(
        "select (select string_agg(a::text, ' ') from hosting_domains.dns_accounts a) \
         || (select string_agg(c::text, ' ') from hosting_domains.dns_changes c) \
         || (select string_agg(s::text, ' ') from credentials.source_secrets s)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    for text in [rows, written(&pool).await, capture.text()] {
        assert!(!text.contains(TOKEN) && !text.contains(wrong), "{text}");
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_the_global_key_is_refused_and_never_sent(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let refused = yard
        .connect(&yard.token, "cfk_a-fake-global-key-of-a-test-account")
        .await;
    assert_eq!(code(&refused), "VALIDATION", "{refused}");
    assert!(refused.to_string().contains("Global API Key"), "{refused}");
    let listed = yard.ask(ACCOUNTS, json!({})).await;
    assert_eq!(listed["data"]["dnsAccounts"], json!([]));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_an_ended_token_says_so_until_a_new_one_replaces_it(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    yard.cloudflare.state().fault = Some(Fault::TokenEnded);
    let read = yard.ask(DOMAINS, json!({ "a": account })).await;
    assert_eq!(code(&read), "VALIDATION", "{read}");
    let listed = yard.ask(ACCOUNTS, json!({})).await;
    let fault = &listed["data"]["dnsAccounts"][0]["fault"];
    assert!(text(fault).contains("refused the token"), "{listed}");

    yard.cloudflare.state().fault = None;
    let query =
        "mutation($i: ConnectDnsAccountInput!) { connectDnsAccount(input: $i) { id fault } }";
    let input = json!({ "provider": "cloudflare", "token": SECOND_TOKEN, "replaces": account });
    let replaced = yard.ask(query, json!({ "i": input })).await;
    let now = &replaced["data"]["connectDnsAccount"];
    assert_eq!(now["id"], json!(account), "{replaced}");
    assert_eq!(now["fault"], Value::Null);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_to_disconnect_forgets_the_token_and_no_record(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let made = yard.prepared(&account, paperless()).await;
    yard.approved(&made).await;
    let query = "mutation($id: ID!) { disconnectDnsAccount(id: $id) }";
    let gone = yard.ask(query, json!({ "id": account })).await;
    assert!(gone["errors"].is_null(), "{gone}");
    let secrets: i64 = sqlx::query_scalar("select count(*) from credentials.source_secrets")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(secrets, 0);
    assert!(
        yard.cloudflare
            .record_named("paperless.example.com")
            .is_some()
    );

    let again = yard.account().await;
    let records = yard.records(&again).await;
    let ours: Vec<_> = (records.iter())
        .filter(|one| one["madeByAnima"] == true)
        .collect();
    assert_eq!(ours.len(), 1, "Anima knows its record again: {records:?}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn d_23_a_key_reads_and_prepares_only_with_the_permission_and_never_decides(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let plain = key(&yard, &[]).await;
    let ask = json!({ "a": account });
    let refused = yard.hub.post(Some(&plain), DOMAINS, ask.clone()).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let refused = yard.prepare(&plain, &account, paperless()).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");

    let agent = key(&yard, &["DNS"]).await;
    let read = yard.hub.post(Some(&agent), DOMAINS, ask).await;
    assert!(read["errors"].is_null(), "{read}");
    let made = yard.prepare(&agent, &account, paperless()).await;
    assert!(made["errors"].is_null(), "{made}");
    let change = &made["data"]["prepareDnsChange"];

    let approve = "mutation($i: ApproveDnsChangeInput!) { approveDnsChange(input: $i) { id } }";
    let exact = json!({ "i": { "id": change["id"], "digest": change["digest"] } });
    let refused = yard.hub.post(Some(&agent), approve, exact.clone()).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let refused = yard.connect(&agent, SECOND_TOKEN).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let query = "mutation($id: ID!) { disconnectDnsAccount(id: $id) }";
    let refused = (yard.hub.post(Some(&agent), query, json!({ "id": account }))).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");

    for (query, variables) in [(approve, exact), (query, json!({ "id": account }))] {
        let body = json!({ "query": query, "variables": variables }).to_string();
        let declared = Request::post("/graphql")
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {}", yard.token))
            .header("anima-actor", "agent")
            .body(Body::from(body))
            .unwrap();
        let (_, declared) = yard.hub.send(declared).await;
        let declared: Value = serde_json::from_str(&declared).unwrap();
        assert_eq!(code(&declared), "FORBIDDEN", "{declared}");
    }
    assert_eq!(yard.cloudflare.state().writes.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_key_with_too_many_proposals_does_not_stop_a_person(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let key = key(&yard, &["DNS"]).await;
    for _ in 0..50 {
        let made = yard.prepare(&key, &account, paperless()).await;
        assert!(made["errors"].is_null(), "{made}");
    }
    let refused = yard.prepare(&key, &account, paperless()).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    yard.prepared(&account, paperless()).await;
}
