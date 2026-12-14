use super::{
    Hub, PUBLIC, PgPool, Router, TARGET, TimeDelta, Value, approval, browser_hub, code, enrol,
    idle_requester, json, operator_cookie, post, prepare_using, signed_in, start,
};

mod settlement;

const RECOVER: &str = "query($input: HostingApplyRecoveryInput!) {
  hostingApplyRecovery(input: $input) {
    rows { operationId requestId applicationId deviceId queuedAt source state failure observedHealth }
    nextCursor
  }
}";

struct Key {
    id: Value,
    secret: String,
}

async fn key(hub: &Hub, login: &str, name: &str, permissions: &[&str]) -> Key {
    let result = hub
        .post(
            Some(login),
            "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { key { id } secret } }",
            json!({ "input": {
            "name": name, "scope": "WRITE", "madeFor": "AGENT", "permissions": permissions,
            "expiresAt": start() + TimeDelta::days(2)
        } }),
        )
        .await;
    let created = &result["data"]["createApiKey"];
    Key {
        id: created["key"]["id"].clone(),
        secret: created["secret"].as_str().expect("a test key").to_owned(),
    }
}

async fn direct(hub: &Hub, login: &str, service: &str) -> Value {
    let result = hub.post(Some(login),
        "mutation($input: ApplicationApplyInput!) { queueApplicationApply(input: $input) { id applicationId } }",
        json!({ "input": { "deviceId": TARGET, "composeFile": format!("services:\n  {service}:\n    image: redis:7\n") } }),
    ).await;
    let job = result["data"]["queueApplicationApply"].clone();
    assert!(job["id"].is_string(), "{result}");
    job
}

async fn read(hub: &Hub, token: &str, input: Value) -> Value {
    hub.post(Some(token), RECOVER, json!({ "input": input }))
        .await
}

fn page(result: &Value) -> &Value {
    let page = &result["data"]["hostingApplyRecovery"];
    assert!(page["rows"].is_array(), "{result}");
    page
}

fn error(result: &Value) -> &Value {
    &result["errors"][0]["extensions"]["code"]
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h77_recovery_obeys_original_key_browser_and_audit_ownership(pool: PgPool) {
    let secret = enrol(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = signed_in(&hub, &code(&secret, start())).await;
    let requester = key(&hub, &login, "first", &["HOSTING_REQUEST"]).await;
    let sibling = key(&hub, &login, "sibling", &["HOSTING_REQUEST"]).await;
    let ordinary = key(&hub, &login, "ordinary", &[]).await;
    let proposal = prepare_using(&hub, &requester.secret).await;
    let direct = direct(&hub, &login, "first").await;

    let sign_in_at = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, sign_in_at)).await;
    let now = sign_in_at + TimeDelta::seconds(30);
    let router = browser_hub(&pool, now);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let approval = approval(&router, &headers, &proposal, &code(&secret, now)).await;
    let receipt = &approval["data"]["approveHostingRequest"];
    let hub = Hub::new(&pool, now);
    let own = read(&hub, &requester.secret, json!({})).await;
    assert_eq!(page(&own)["rows"].as_array().unwrap().len(), 1);
    assert_eq!(page(&own)["rows"][0]["operationId"], receipt["jobId"]);
    assert_eq!(page(&own)["rows"][0]["requestId"], proposal["id"]);
    let foreign = read(&hub, &sibling.secret, json!({})).await;
    assert_eq!(page(&foreign)["rows"], json!([]));
    assert_eq!(
        error(&read(&hub, &ordinary.secret, json!({})).await),
        "FORBIDDEN"
    );
    assert_eq!(
        error(&read(&hub, &requester.secret, json!({ "source": "DIRECT" })).await),
        "FORBIDDEN"
    );

    let signed_in = read(&hub, &login, json!({})).await;
    assert_eq!(page(&signed_in)["rows"].as_array().unwrap().len(), 1);
    assert_eq!(page(&signed_in)["rows"][0]["operationId"], direct["id"]);
    assert_eq!(page(&signed_in)["rows"][0]["requestId"], Value::Null);
    let browser = post(&router, &headers, RECOVER, json!({ "input": {} }))
        .await
        .json();
    assert_eq!(page(&browser)["rows"].as_array().unwrap().len(), 2);

    assert_revoked(
        (&hub, &login),
        (&router, &headers),
        requester,
        &page(&signed_in)["rows"],
    )
    .await;
}

async fn assert_revoked(
    (hub, login): (&Hub, &str),
    (router, headers): (&Router, &[(&str, &str)]),
    requester: Key,
    direct_rows: &Value,
) {
    let result = hub
        .post(
            Some(login),
            "mutation($id: ID!) { revokeApiKey(id: $id) }",
            json!({ "id": requester.id }),
        )
        .await;
    assert_eq!(result["data"]["revokeApiKey"], requester.id);
    assert_eq!(
        error(&read(hub, &requester.secret, json!({})).await),
        "UNAUTHENTICATED"
    );
    let after = read(hub, login, json!({ "source": "DIRECT" })).await;
    assert_eq!(&page(&after)["rows"], direct_rows);
    let browser = post(router, headers, RECOVER, json!({ "input": {} }))
        .await
        .json();
    assert_eq!(&page(&browser)["rows"], direct_rows);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h77_same_origin_browser_cannot_recover_an_idle_originating_login(pool: PgPool) {
    let secret = enrol(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = signed_in(&hub, &code(&secret, start())).await;
    let proposal = prepare_using(&hub, &login).await;
    let sign_in_at = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, sign_in_at)).await;
    let now = sign_in_at + TimeDelta::seconds(30);
    let router = browser_hub(&pool, now);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let approved = approval(&router, &headers, &proposal, &code(&secret, now)).await;
    let queued = &approved["data"]["approveHostingRequest"]["jobId"];
    assert!(queued.is_string(), "{approved}");

    let input = json!({ "input": { "source": "HANDOFF" } });
    idle_requester(&pool, &proposal, Some(now - TimeDelta::seconds(29)), 30).await;
    let active = post(&router, &headers, RECOVER, input.clone()).await.json();
    assert_eq!(page(&active)["rows"][0]["operationId"], *queued);
    for last_used in [Some(now - TimeDelta::seconds(30)), None] {
        idle_requester(&pool, &proposal, last_used, 30).await;
        let expired = post(&router, &headers, RECOVER, input.clone()).await.json();
        assert_eq!(page(&expired)["rows"], json!([]));
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h77_recovery_finds_a_finished_apply_after_the_legacy_feed_window(pool: PgPool) {
    crate::hub::set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let queued = direct(&hub, &login, "archive").await;
    sqlx::query("update jobs.jobs set state = 'done', ended_at = $1, state_changed_at = $1,
        result = $2 where id::text = $3")
        .bind(start() + TimeDelta::seconds(10))
        .bind(json!({ "outcome": "done", "cause": null, "seconds": 10, "health": "unhealthy",
            "cleanup": { "isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none" } }))
        .bind(queued["id"].as_str().unwrap()).execute(&pool).await.unwrap();
    let later = Hub::new(&pool, start() + TimeDelta::minutes(20));
    let legacy = later
        .post(
            Some(&login),
            "query($device: ID!) { applicationApplies(deviceId: $device) { id } }",
            json!({ "device": TARGET }),
        )
        .await;
    assert_eq!(legacy["data"]["applicationApplies"], json!([]));
    let recovered = read(&later, &login, json!({ "state": "DONE" })).await;
    assert_eq!(page(&recovered)["rows"][0]["operationId"], queued["id"]);
    assert_eq!(page(&recovered)["rows"][0]["observedHealth"], "UNHEALTHY");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h77_recovery_continuation_is_ordered_bound_and_expires(pool: PgPool) {
    crate::hub::set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let older = direct(&hub, &login, "older").await;
    let newer = direct(&hub, &login, "newer").await;
    let initial = read(&hub, &login, json!({ "first": 1, "state": "QUEUED" })).await;
    assert_eq!(page(&initial)["rows"][0]["operationId"], newer["id"]);
    let cursor = page(&initial)["nextCursor"].as_str().expect("another page");
    let tail = json!({ "first": 1, "state": "QUEUED", "after": cursor });
    let following = read(&hub, &login, tail.clone()).await;
    assert_eq!(page(&following)["rows"][0]["operationId"], older["id"]);
    assert_eq!(page(&following)["nextCursor"], Value::Null);
    let filtered = read(
        &hub,
        &login,
        json!({ "applicationId": older["applicationId"], "deviceId": TARGET }),
    )
    .await;
    assert_eq!(page(&filtered)["rows"][0]["operationId"], older["id"]);
    let mut changed = tail.clone();
    changed["state"] = json!("DONE");
    assert_eq!(error(&read(&hub, &login, changed).await), "VALIDATION");
    let mut tampered = tail.clone();
    tampered["after"] = json!(format!("{cursor}A"));
    assert_eq!(error(&read(&hub, &login, tampered).await), "VALIDATION");
    let second_login = hub.token().await;
    assert_eq!(
        error(&read(&hub, &second_login, tail.clone()).await),
        "VALIDATION"
    );
    let later = Hub::new(&pool, start() + TimeDelta::minutes(11));
    assert_eq!(error(&read(&later, &login, tail).await), "VALIDATION");
}
