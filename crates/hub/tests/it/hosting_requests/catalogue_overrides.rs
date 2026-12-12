use serde_json::json;
use sqlx::PgPool;

use super::{DEVICE, Hub, error, key, set_operator, start};

const PLAN: &str = "query($input: CatalogueOverrideProposalInput!) {
    catalogueOverridePlan(input:$input) { digest } }";
const EXACT: &str =
    "query($id: ID!) { catalogueOverrideRequest(id:$id) { id admission { reason } } }";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h75_request_grant_stays_inert_and_cannot_reach_browser_roots(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let scoped = key(&hub, &login, "override", &["CATALOGUE_OVERRIDE_REQUEST"]).await;
    let ordinary = key(&hub, &login, "generic", &["HOSTING_REQUEST"]).await;
    let entry = hub
        .post(
            Some(&ordinary),
            "{ catalogueEntry(id:\"vaultwarden\") { hostingRevision overrideSlots { id } } }",
            json!({}),
        )
        .await;
    assert_eq!(
        entry["data"]["catalogueEntry"]["overrideSlots"],
        json!([]),
        "{entry}"
    );
    let input = json!({ "input": {
        "entryId": "vaultwarden", "deviceId": DEVICE,
        "recipeRevision": entry["data"]["catalogueEntry"]["hostingRevision"],
        "changes": [{ "slot":"port", "value":{"publishedPort":41010} }],
    } });
    assert_eq!(
        error(&hub.post(Some(&ordinary), PLAN, input.clone()).await),
        "FORBIDDEN"
    );
    assert_eq!(
        error(&hub.post(Some(&scoped), PLAN, input).await),
        "NOT_FOUND"
    );

    let id = uuid::Uuid::nil();
    let received = hub.post(Some(&scoped), EXACT, json!({ "id": id })).await;
    assert_eq!(
        received,
        json!({ "data": { "catalogueOverrideRequest": null } })
    );
    let check = "mutation($input:CatalogueOverrideReviewInput!) {
        checkCatalogueOverrideAdmission(input:$input) { id } }";
    let approve = "mutation($input:CatalogueOverrideApprovalInput!) {
        approveCatalogueOverride(input:$input) { id } }";
    let review = "query($id: ID!) { catalogueOverrideReview(id:$id) { id } }";
    for (query, variables) in [
        (review, json!({"id": id})),
        (check, json!({"input":{"id": id, "revision": 1}})),
        (
            approve,
            json!({"input":{"id": id, "revision":1, "planDigest":"a".repeat(64), "totpCode":"000000"}}),
        ),
    ] {
        for credential in [&login, &scoped] {
            let refused = hub.post(Some(credential), query, variables.clone()).await;
            assert_eq!(error(&refused), "FORBIDDEN", "{refused}");
        }
    }
    let recorded: i64 = sqlx::query_scalar("select count(*) from jobs.jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(recorded, 0);
}

#[path = "catalogue_overrides/privacy.rs"]
mod privacy;
