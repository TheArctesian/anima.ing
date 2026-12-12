mod ingress;
mod races;

use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{PUBLIC, browser_hub, browser_token, cookie, post};
use crate::hub::{Hub, set_operator, start};

const PREPARE: &str = "mutation($input: HostingDomainInput!) {
    prepareHostingDomainConnection(input: $input) { id proposedZone zone state reviewPath }
}";
const SELECT: &str = "mutation($id: ID!, $zone: String!) {
    selectHostingDomainZone(id: $id, zone: $zone) { id zone state selectedAt lastVerifiedAt account capabilities }
}";
const STATUS: &str = "query($id: ID!) {
    hostingDomainStatus(id: $id) { id zone state lastVerifiedAt account capabilities }
}";
const ZONES: &str = "{ hostingDomainZones { zone } }";

async fn agent_key(hub: &Hub, login: &str, name: &str, allowed: bool) -> (String, String) {
    let permissions = if allowed {
        vec!["HOSTING_DOMAIN_REQUEST"]
    } else {
        Vec::new()
    };
    let answer = hub
        .post(
            Some(login),
            "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { key { id } secret } }",
            json!({ "input": {
            "name": name, "scope": "WRITE", "madeFor": "AGENT", "permissions": permissions,
            "expiresAt": start() + TimeDelta::days(1)
        } }),
        )
        .await;
    let key = &answer["data"]["createApiKey"];
    (
        key["key"]["id"].as_str().unwrap().to_owned(),
        key["secret"].as_str().unwrap().to_owned(),
    )
}

fn manual(zone: &str) -> Value {
    json!({ "input": { "provider": "MANUAL", "zone": zone } })
}

fn code(response: &Value) -> &Value {
    &response["errors"][0]["extensions"]["code"]
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h115_the_browser_confirms_the_exact_zone_and_dns_proof_remains_pending(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let (_, key) = agent_key(&hub, &login, "domain agent", true).await;
    let (_, ordinary) = agent_key(&hub, &login, "ordinary agent", false).await;
    assert_eq!(
        code(
            &hub.post(Some(&ordinary), PREPARE, manual("example.test"))
                .await
        ),
        "FORBIDDEN"
    );
    let invalid = hub
        .post(Some(&key), PREPARE, manual("*.example.test"))
        .await;
    assert_eq!(code(&invalid), "VALIDATION");
    let provider = hub
        .post(
            Some(&key),
            PREPARE,
            json!({ "input": { "provider": "CLOUDFLARE" } }),
        )
        .await;
    assert_eq!(code(&provider), "UNAVAILABLE");

    let answer = hub
        .post(Some(&key), PREPARE, manual(" Example.Test. "))
        .await;
    let request = &answer["data"]["prepareHostingDomainConnection"];
    let id = request["id"].as_str().expect("request ID");
    assert_eq!(request["proposedZone"], "example.test");
    assert_eq!(
        request["reviewPath"],
        format!("/hosting/routes/domain/{id}")
    );
    assert_eq!(request["state"], "PENDING_REVIEW");
    assert_eq!(request["zone"], Value::Null);
    let exact = json!({ "id": id, "zone": "example.test" });
    for token in [&login, &key] {
        assert_eq!(
            code(&hub.post(Some(token), SELECT, exact.clone()).await),
            "FORBIDDEN"
        );
    }

    let browser = browser_hub(&pool, start());
    let cookie = cookie(&browser_token(&browser).await);
    let cross = post(
        &browser,
        &[("origin", "https://other.example"), ("cookie", &cookie)],
        SELECT,
        exact.clone(),
    )
    .await
    .json();
    assert_eq!(code(&cross), "UNAUTHENTICATED");
    let headers = [("origin", PUBLIC), ("cookie", cookie.as_str())];
    let wrong = post(
        &browser,
        &headers,
        SELECT,
        json!({ "id": id, "zone": "other.test" }),
    )
    .await
    .json();
    assert_eq!(code(&wrong), "CONFLICT");
    let confirmed = post(&browser, &headers, SELECT, exact.clone()).await.json();
    let later_browser = browser_hub(&pool, start() + TimeDelta::minutes(32));
    let repeat = post(&later_browser, &headers, SELECT, exact).await.json();
    assert_eq!(repeat, confirmed);
    let confirmation = &confirmed["data"]["selectHostingDomainZone"];
    assert_eq!(confirmation["zone"], "example.test");
    assert_eq!(confirmation["state"], "PENDING_DNS_PROOF");
    assert_eq!(confirmation["lastVerifiedAt"], Value::Null);
    assert_eq!(confirmation["account"], Value::Null);
    assert_eq!(confirmation["capabilities"], json!([]));
    let routes: i64 = sqlx::query_scalar("select count(*) from routes.route")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(routes, 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h115_revoking_one_requester_keeps_the_other_zone_and_operator_records(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let (first_key_id, first) = agent_key(&hub, &login, "first domain agent", true).await;
    let (_, second) = agent_key(&hub, &login, "second domain agent", true).await;
    let browser = browser_hub(&pool, start());
    let cookie = cookie(&browser_token(&browser).await);
    let headers = [("origin", PUBLIC), ("cookie", cookie.as_str())];
    let first_draft = hub.post(Some(&first), PREPARE, manual("first.test")).await;
    let second_draft = hub
        .post(Some(&second), PREPARE, manual("second.test"))
        .await;
    let pending = hub
        .post(Some(&first), PREPARE, manual("pending.test"))
        .await;
    let first_id = &first_draft["data"]["prepareHostingDomainConnection"]["id"];
    let second_id = &second_draft["data"]["prepareHostingDomainConnection"]["id"];
    let pending_id = &pending["data"]["prepareHostingDomainConnection"]["id"];
    for (id, zone) in [(first_id, "first.test"), (second_id, "second.test")] {
        let result = post(
            &browser,
            &headers,
            SELECT,
            json!({ "id": id, "zone": zone }),
        )
        .await
        .json();
        assert_eq!(
            result["data"]["selectHostingDomainZone"]["state"],
            "PENDING_DNS_PROOF"
        );
    }
    let foreign = hub
        .post(Some(&second), STATUS, json!({ "id": first_id }))
        .await;
    let unknown = hub
        .post(Some(&second), STATUS, json!({ "id": uuid::Uuid::nil() }))
        .await;
    assert_eq!(foreign, unknown);
    assert_eq!(foreign["data"]["hostingDomainStatus"], Value::Null);

    let revoked = hub
        .post(
            Some(&login),
            "mutation($id: ID!) { revokeApiKey(id: $id) }",
            json!({ "id": first_key_id }),
        )
        .await;
    assert_eq!(revoked["data"]["revokeApiKey"], first_key_id);
    assert_eq!(
        code(&hub.post(Some(&first), ZONES, json!({})).await),
        "UNAUTHENTICATED"
    );
    let own = hub.post(Some(&second), ZONES, json!({})).await;
    assert_eq!(
        own["data"]["hostingDomainZones"],
        json!([{ "zone": "second.test" }])
    );
    let all = post(&browser, &headers, ZONES, json!({})).await.json();
    assert_eq!(
        all["data"]["hostingDomainZones"],
        json!([{ "zone": "first.test" }, { "zone": "second.test" }])
    );
    let gone = post(
        &browser,
        &headers,
        SELECT,
        json!({ "id": pending_id, "zone": "pending.test" }),
    )
    .await
    .json();
    assert_eq!(code(&gone), "FORBIDDEN");
}
