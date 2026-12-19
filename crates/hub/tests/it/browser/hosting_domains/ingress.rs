#[cfg(unix)]
mod provider;
#[cfg(unix)]
mod wildcard;

use std::{net::IpAddr, sync::Arc};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::{access::PublicOrigin, events::Bus},
    router_at,
    schema::build_schema,
};
use axum::Router;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{PREPARE, PUBLIC, SELECT, agent_key, browser_token, code, cookie, manual, post};
use crate::hub::{Hub, dependencies, set_operator, start};

const DRAFT: &str = "mutation($input: HostingDomainIngressInput!) {
    prepareHostingDomainIngress(input: $input) { id connectionId zone mode state digest expectedRevision revision record { kind value } }
}";
const CONFIRM: &str = "mutation($input: HostingDomainIngressSelection!) {
    selectHostingDomainIngress(input: $input) { id zone state revision digest guidanceState record { kind value } }
}";
const INSPECT: &str = "query($connection: ID!, $request: ID) {
    hostingDomainIngress(connectionId: $connection, requestId: $request) {
        current { id revision configurationMatches guidanceState } proposal { id state }
        modes { mode available reason } dnsProof originReachability certificate serving
    }
}";

fn app(pool: &PgPool, address: &str) -> Router {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
    let mut parts = dependencies(pool, clock.clone(), Bus::new(16));
    let config = Arc::make_mut(&mut parts.config);
    config.routes.public_address = Some(address.parse::<IpAddr>().unwrap());
    config.routes.socket = Some("/tmp/h116-fixture.sock".into());
    config.routes.proxy_uid = Some(1000);
    router_at(
        build_schema(parts),
        pool.clone(),
        clock,
        PublicOrigin::new(PUBLIC.to_owned()),
    )
}

async fn confirm_zone(app: &Router, headers: &[(&str, &str)], token: &str, zone: &str) -> Value {
    let bearer = format!("Bearer {token}");
    let draft = post(app, &[("authorization", &bearer)], PREPARE, manual(zone))
        .await
        .json();
    let id = &draft["data"]["prepareHostingDomainConnection"]["id"];
    let reply = post(app, headers, SELECT, json!({ "id": id, "zone": zone }))
        .await
        .json();
    assert_eq!(
        reply["data"]["selectHostingDomainZone"]["state"],
        "PENDING_DNS_PROOF"
    );
    id.clone()
}

async fn prepare(app: &Router, token: &str, connection: &Value, revision: Option<i32>) -> Value {
    let bearer = format!("Bearer {token}");
    post(
        app,
        &[("authorization", &bearer)],
        DRAFT,
        json!({ "input": {
        "connectionId": connection, "mode": "MANUAL_DNS", "expectedRevision": revision
    } }),
    )
    .await
    .json()["data"]["prepareHostingDomainIngress"]
        .clone()
}

fn confirmation(proposal: &Value) -> Value {
    json!({ "input": {
        "connectionId": proposal["connectionId"],
        "requestId": proposal["id"],
        "digest": proposal["digest"],
        "expectedRevision": proposal["expectedRevision"],
    } })
}

#[cfg(unix)]
async fn assert_pending_observations(
    app: &Router,
    headers: &[(&str, &str)],
    connection: &Value,
    pool: &PgPool,
) {
    let status = post(app, headers, INSPECT, json!({ "connection": connection }))
        .await
        .json();
    let view = &status["data"]["hostingDomainIngress"];
    assert_eq!(view["current"]["configurationMatches"], false);
    assert_eq!(view["current"]["guidanceState"], "PREVIOUS");
    assert_eq!(view["dnsProof"], "PENDING");
    for field in ["originReachability", "certificate", "serving"] {
        assert_eq!(view[field], "UNKNOWN");
    }
    let route_count: i64 = sqlx::query_scalar("select count(*) from routes.route")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(route_count, 0);
}

#[cfg(unix)]
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h116_configuration_drift_refuses_a_pending_proposal_and_records_no_observations(
    pool: PgPool,
) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let (_, key) = agent_key(&hub, &login, "requester", true).await;
    let original = app(&pool, "8.8.8.8");
    let session = cookie(&browser_token(&original).await);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let connection = confirm_zone(&original, &headers, &key, "manual.test").await;
    let original_proposal = prepare(&original, &key, &connection, None).await;
    assert_eq!(
        original_proposal["record"],
        json!({ "kind": "A", "value": "8.8.8.8" })
    );

    let updated = app(&pool, "2606:4700:4700::1111");
    let refused = post(
        &updated,
        &headers,
        CONFIRM,
        confirmation(&original_proposal),
    )
    .await
    .json();
    assert_eq!(code(&refused), "CONFLICT");
    let proposal = prepare(&updated, &key, &connection, None).await;
    assert_eq!(
        proposal["record"],
        json!({ "kind": "AAAA", "value": "2606:4700:4700::1111" })
    );
    let selected = post(&updated, &headers, CONFIRM, confirmation(&proposal))
        .await
        .json();
    let selected = &selected["data"]["selectHostingDomainIngress"];
    assert_eq!(selected["revision"], 1);
    assert_eq!(selected["guidanceState"], "SELECTED");
    let replay = post(&original, &headers, CONFIRM, confirmation(&proposal))
        .await
        .json();
    let replay = &replay["data"]["selectHostingDomainIngress"];
    assert_eq!(replay["guidanceState"], "PREVIOUS");
    for kept in ["id", "revision", "digest", "record"] {
        assert_eq!(replay[kept], selected[kept]);
    }

    assert_pending_observations(&original, &headers, &connection, &pool).await;
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h116_concurrent_confirmations_use_one_revision_and_revocation_blocks_pending_work(
    pool: PgPool,
) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let (key_id, key) = agent_key(&hub, &login, "requester", true).await;
    let (_, other) = agent_key(&hub, &login, "other requester", true).await;
    let app = app(&pool, "::ffff:8.8.8.8");
    let session = cookie(&browser_token(&app).await);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let connection = confirm_zone(&app, &headers, &key, "manual.test").await;
    let first = prepare(&app, &key, &connection, None).await;
    let second = prepare(&app, &key, &connection, None).await;
    assert_eq!(first["record"], Value::Null);
    assert_eq!(first["state"], "PENDING_REVIEW");
    let forged = post(
        &app,
        &[("authorization", &format!("Bearer {key}"))],
        CONFIRM,
        confirmation(&first),
    )
    .await
    .json();
    assert_eq!(code(&forged), "FORBIDDEN");
    assert_one_confirmation(&app, &headers, &first, &second).await;
    assert_foreign_connection_is_hidden(&app, &other, &connection).await;
    let replacement = prepare(&app, &key, &connection, Some(1)).await;
    let revoked = hub
        .post(
            Some(&login),
            "mutation($id: ID!) { revokeApiKey(id: $id) }",
            json!({ "id": key_id }),
        )
        .await;
    assert_eq!(revoked["data"]["revokeApiKey"], key_id);
    let refused = post(&app, &headers, CONFIRM, confirmation(&replacement))
        .await
        .json();
    assert_eq!(code(&refused), "FORBIDDEN");
}

async fn assert_one_confirmation(
    app: &Router,
    headers: &[(&str, &str)],
    first: &Value,
    second: &Value,
) {
    let (left, right) = tokio::join!(
        post(app, headers, CONFIRM, confirmation(first)),
        post(app, headers, CONFIRM, confirmation(second))
    );
    let replies = [left.json(), right.json()];
    assert_eq!(
        replies
            .iter()
            .filter(|reply| reply["data"]["selectHostingDomainIngress"]["revision"] == 1)
            .count(),
        1
    );
    assert_eq!(
        replies
            .iter()
            .filter(|reply| code(reply) == "CONFLICT")
            .count(),
        1
    );
}

async fn assert_foreign_connection_is_hidden(app: &Router, other: &str, connection: &Value) {
    let other = format!("Bearer {other}");
    let foreign = post(
        app,
        &[("authorization", &other)],
        INSPECT,
        json!({ "connection": connection }),
    )
    .await
    .json();
    let missing = post(
        app,
        &[("authorization", &other)],
        INSPECT,
        json!({ "connection": uuid::Uuid::nil() }),
    )
    .await
    .json();
    assert_eq!(foreign, missing);
}
