use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::hub::Hub;

use super::{code, issued, signed_in, start};

async fn issue_key(hub: &Hub, token: &str, name: &str, permission: &str) -> Value {
    hub.post(
        Some(token),
        "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { key { id permissions } } }",
        json!({ "input": { "name": name, "scope": "WRITE", "madeFor": "AGENT",
            "permissions": [permission], "expiresAt": start() + TimeDelta::days(1) } }),
    )
    .await
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h113_linked_command_line_cannot_delegate_route_grants_but_can_prepare(pool: PgPool) {
    let (hub, login) = signed_in(&pool).await;
    let command_line = issued(&hub, &login, "disposable-worker").await;
    for (name, permission) in [
        ("route-add", "HOSTING_ROUTE_REQUEST"),
        ("route-removal", "HOSTING_ROUTE_REMOVAL_REQUEST"),
    ] {
        let denied = issue_key(&hub, &command_line, name, permission).await;
        assert_eq!(code(&denied), "FORBIDDEN", "{denied}");
        let granted = issue_key(&hub, &login, name, permission).await;
        assert_eq!(
            granted["data"]["createApiKey"]["key"]["permissions"],
            json!([permission])
        );
    }
    let existing = issue_key(&hub, &command_line, "policy", "DEVICE_POLICY").await;
    assert_eq!(
        existing["data"]["createApiKey"]["key"]["permissions"],
        json!(["DEVICE_POLICY"])
    );
    let prepared = hub.post(
        Some(&command_line),
        "mutation($input: HostingRouteRemovalInput!) { prepareHostingRouteRemoval(input: $input) { state } }",
        json!({ "input": { "routeId": Uuid::now_v7(), "expectedName": "photos.apps.example.net",
            "applicationId": Uuid::now_v7(), "deviceId": Uuid::now_v7() } }),
    ).await;
    assert_eq!(
        prepared["data"]["prepareHostingRouteRemoval"]["state"],
        "PENDING_REVIEW"
    );
}
