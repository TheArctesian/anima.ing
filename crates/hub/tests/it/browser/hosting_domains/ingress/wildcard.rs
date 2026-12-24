mod admission;
mod commit;
mod ledger;
mod recovery;
mod requesters;
mod restore;
mod retry;
mod witness;

use super::{
    Arc, Bus, CONFIRM, Clock, FixedClock, Hub, PUBLIC, PgPool, PublicOrigin, Router, Value,
    agent_key, browser_token, build_schema, code, confirm_zone, confirmation, cookie, dependencies,
    json, post, prepare, router_at, set_operator, start,
};

const PREVIEW: &str = "query($connection: ID!, $revision: Int!) {
    hostingDomainWildcardPreview(connectionId: $connection, expectedIngressRevision: $revision) {
        connectionId zone ingressRevision digest state action
        desired { owner kind value ttlSeconds }
        evidence { ownership wildcard apex explicitRecords delegation originReachability certificateCoverage serving }
    }
}";

pub(super) fn fixture_app(pool: &PgPool, address: Option<&str>, trusted: bool) -> Router {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
    let mut parts = dependencies(pool, clock.clone(), Bus::new(16));
    let config = Arc::make_mut(&mut parts.config);
    config.public_origin = "https://hub.control.test".into();
    config.public_origin_given = trusted;
    config.routes.cookie_domains = vec!["Auth.Customer.Test.".into()];
    config.routes.public_address = address.map(|value| value.parse().unwrap());
    config.routes.socket = Some("/tmp/h117-fixture.sock".into());
    config.routes.proxy_uid = Some(1000);
    router_at(
        build_schema(parts),
        pool.clone(),
        clock,
        PublicOrigin::new(PUBLIC.to_owned()),
    )
}

async fn selected(app: &Router, headers: &[(&str, &str)], key: &str, zone: &str) -> Value {
    let connection = confirm_zone(app, headers, key, zone).await;
    let proposal = prepare(app, key, &connection, None).await;
    let confirmed = post(app, headers, CONFIRM, confirmation(&proposal))
        .await
        .json();
    assert_eq!(
        confirmed["data"]["selectHostingDomainIngress"]["revision"],
        1
    );
    connection
}

pub(super) async fn read(app: &Router, token: &str, connection: &Value, revision: i32) -> Value {
    post(
        app,
        &[("authorization", &format!("Bearer {token}"))],
        PREVIEW,
        json!({ "connection": connection, "revision": revision }),
    )
    .await
    .json()
}

fn expected_evidence() -> Value {
    json!({
        "ownership": "PENDING", "wildcard": "UNKNOWN", "apex": "UNKNOWN", "explicitRecords": "UNKNOWN",
        "delegation": "UNKNOWN", "originReachability": "UNKNOWN", "certificateCoverage": "UNKNOWN", "serving": "UNKNOWN",
    })
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h117_manual_preview_binds_the_reviewed_target_and_never_changes_dns_or_routes(
    pool: PgPool,
) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let (_, key) = agent_key(&hub, &login, "preview requester", true).await;
    let app = fixture_app(&pool, Some("8.8.8.8"), true);
    let browser = cookie(&browser_token(&app).await);
    let headers = [("origin", PUBLIC), ("cookie", browser.as_str())];
    let zone = "NotControl.Test.";
    let connection = selected(&app, &headers, &key, zone).await;
    let agent = read(&app, &key, &connection, 1).await;
    let browser = post(
        &app,
        &headers,
        PREVIEW,
        json!({ "connection": connection, "revision": 1 }),
    )
    .await
    .json();
    assert_eq!(agent, browser);
    let preview = &agent["data"]["hostingDomainWildcardPreview"];
    assert_eq!(preview["connectionId"], connection);
    assert_eq!(preview["zone"], "notcontrol.test");
    assert_eq!(preview["ingressRevision"], 1);
    assert_eq!(
        preview["desired"],
        json!({ "owner": "*.notcontrol.test", "kind": "A", "value": "8.8.8.8", "ttlSeconds": null })
    );
    assert!(preview.get("priorRecord").is_none());
    assert_eq!(preview["evidence"], expected_evidence());
    assert_eq!(preview["state"], "DESIRED_RECORD");
    assert_eq!(preview["action"], "PREVIEW_ONLY");
    let digest = preview["digest"].as_str().unwrap();
    assert_eq!(digest.len(), 64);
    assert!(
        digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    );

    let drifted = fixture_app(&pool, Some("2606:4700:4700::1111"), true);
    assert_eq!(
        code(&read(&drifted, &key, &connection, 1).await),
        "CONFLICT"
    );
    assert_eq!(code(&read(&app, &key, &connection, 2).await), "CONFLICT");
    assert_eq!(code(&read(&app, &key, &connection, 0).await), "VALIDATION");
    assert_ne!(read(&app, &key, &connection, 1).await["data"], Value::Null);
    let counts: (i64, i64) = sqlx::query_as("select (select count(*) from routes.route), (select count(*) from hosting_domains.ingress_requests)")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(counts, (0, 1));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h117_exact_owner_and_protected_namespace_are_checked_without_disclosure(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let (key_id, key) = agent_key(&hub, &login, "preview requester", true).await;
    let (_, other) = agent_key(&hub, &login, "another requester", true).await;
    let (_, unpermitted) = agent_key(&hub, &login, "ordinary key", false).await;
    let app = fixture_app(&pool, None, true);
    let browser = cookie(&browser_token(&app).await);
    let headers = [("origin", PUBLIC), ("cookie", browser.as_str())];
    let allowed = selected(&app, &headers, &key, "unbound.test").await;
    let preview = read(&app, &key, &allowed, 1).await;
    let preview = &preview["data"]["hostingDomainWildcardPreview"];
    assert_eq!(preview["state"], "TARGET_UNCONFIGURED");
    assert_eq!(preview["desired"], Value::Null);
    assert_eq!(preview["evidence"], expected_evidence());
    let absent = read(&app, &other, &json!(uuid::Uuid::nil()), 1).await;
    assert_eq!(read(&app, &other, &allowed, 1).await, absent);
    assert_eq!(
        code(&read(&app, &unpermitted, &allowed, 1).await),
        "FORBIDDEN"
    );

    assert_protection(&app, &headers, &key).await;
    let unidentified = fixture_app(&pool, None, false);
    let blocked = read(&unidentified, &key, &allowed, 1).await;
    assert_eq!(code(&blocked), "UNAVAILABLE");
    let response = hub
        .post(
            Some(&login),
            "mutation($id: ID!) { revokeApiKey(id: $id) }",
            json!({ "id": key_id }),
        )
        .await;
    assert_eq!(response["data"]["revokeApiKey"], key_id);
    let revoked = read(&app, &key, &allowed, 1).await;
    assert_eq!(revoked["data"]["hostingDomainWildcardPreview"], Value::Null);
    assert_eq!(code(&revoked), "UNAUTHENTICATED");
}

async fn assert_protection(app: &Router, headers: &[(&str, &str)], key: &str) {
    for protected in [
        "control.test",
        "hub.control.test",
        "child.auth.customer.test",
    ] {
        let connection = selected(app, headers, key, protected).await;
        let blocked = read(app, key, &connection, 1).await;
        assert_eq!(code(&blocked), "FORBIDDEN");
        assert_eq!(blocked["data"]["hostingDomainWildcardPreview"], Value::Null);
        assert_eq!(
            blocked["errors"][0]["message"],
            "The wildcard overlaps a protected Hub namespace."
        );
    }
}
