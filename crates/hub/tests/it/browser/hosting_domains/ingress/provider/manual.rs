//! H184: manual verification stays available while the provider modes are refused. The H115 and
//! H116 refusals, the manual ingress and the H117 preview are real Hub calls.

use super::{Fixture, INSPECT, PREPARE, PgPool, Value, code, fixture, json, manual, post};

const INGRESS: &str = "mutation($input: HostingDomainIngressInput!) {
    prepareHostingDomainIngress(input: $input) { id }
}";
const STATUS: &str = "query($id: ID!) {
    hostingDomainStatus(id: $id) {
        provider state account capabilities lastVerifiedAt credentialExpiresAt reconnectReason
    }
}";

async fn as_key(hub: &Fixture, query: &str, variables: Value) -> Value {
    let bearer = format!("Bearer {}", hub.key);
    post(hub.app(), &[("authorization", &bearer)], query, variables)
        .await
        .json()
}

async fn assert_provider_modes_refused(hub: &Fixture) {
    let cloudflare = json!({ "input": { "provider": "CLOUDFLARE", "zone": "example.test" } });
    assert_eq!(code(&as_key(hub, PREPARE, cloudflare).await), "UNAVAILABLE");
    let other = as_key(hub, PREPARE, manual("other.test")).await;
    let state = &other["data"]["prepareHostingDomainConnection"]["state"];
    assert_eq!(state, "PENDING_REVIEW", "{other}");
    for mode in ["CLOUDFLARE_TUNNEL", "PUBLIC_ORIGIN"] {
        let input = json!({ "input": { "connectionId": hub.connection, "mode": mode } });
        assert_eq!(
            code(&as_key(hub, INGRESS, input).await),
            "UNAVAILABLE",
            "{mode}"
        );
    }
    let variables = json!({ "connection": hub.connection });
    let inspected = post(hub.app(), &hub.headers(), INSPECT, variables)
        .await
        .json();
    let modes = &inspected["data"]["hostingDomainIngress"]["modes"];
    assert_eq!(
        *modes,
        json!([
            { "mode": "MANUAL_DNS", "available": true, "reason": null },
            { "mode": "PUBLIC_ORIGIN", "available": false, "reason": "PUBLIC_PROBE_REVIEW_REQUIRED" },
            { "mode": "CLOUDFLARE_TUNNEL", "available": false, "reason": "PROVIDER_SCOPE_REVIEW_REQUIRED" },
        ])
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h184_manual_verification_stays_available_after_each_provider_refusal(pool: PgPool) {
    let hub = fixture(&pool).await;
    assert_provider_modes_refused(&hub).await;

    hub.confirm_ingress(None).await;
    let preview = hub.preview(1).await;
    let preview = &preview["data"]["hostingDomainWildcardPreview"];
    assert_eq!(preview["state"], "DESIRED_RECORD");
    assert_eq!(preview["action"], "PREVIEW_ONLY");
    assert_eq!(preview["evidence"]["ownership"], "PENDING");
    // No provider fact reaches the connection: the K1 fields stay empty without accepted evidence.
    let status = as_key(&hub, STATUS, json!({ "id": hub.connection })).await;
    assert_eq!(
        status["data"]["hostingDomainStatus"],
        json!({
            "provider": "MANUAL", "state": "PENDING_DNS_PROOF", "account": null, "capabilities": [],
            "lastVerifiedAt": null, "credentialExpiresAt": null, "reconnectReason": null,
        })
    );
    let routes: i64 = sqlx::query_scalar("select count(*) from routes.route")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(routes, 0);
}
