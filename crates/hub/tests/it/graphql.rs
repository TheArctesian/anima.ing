use std::sync::Arc;

use anima_hub::{
    clock::{Clock, SystemClock},
    fleet::events::Bus,
    router,
    schema::{HubSchema, build_schema},
};
use axum::{body::Body, http::Request};
use serde_json::json;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower::ServiceExt;

use crate::hub::{Hub, dependencies, set_operator, start};

/// A schema whose pool never connects: these requests are refused or fail validation before
/// any query.
fn schema() -> (HubSchema, PgPool, Arc<dyn Clock>) {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://nobody@127.0.0.1:1/none")
        .unwrap();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let schema = build_schema(dependencies(&pool, clock.clone(), Bus::new(1)));
    (schema, pool, clock)
}

#[tokio::test]
async fn api_003_t3_signed_out_documents_that_fail_validation_get_one_unauthenticated() {
    let login = r#"login(input: { username: "operator", password: "guess" }) { token }"#;
    let documents = [
        "{ __typename } fragment F on Query { nosuch }".to_owned(),
        "{ __typename } fragment F on NoSuchType { id }".to_owned(),
        "query($x: NoSuchType) { __typename }".to_owned(),
        "query @nosuch { __typename }".to_owned(),
        format!("mutation {{ {login} }} fragment F on Operator {{ nosuch }}"),
        "mutation { login(input: { username: \"a\", password: \"b\" }) { tokn } }".to_owned(),
        "{ __typename } fragment F on Device { id }".to_owned(),
        "query($x: Device) { __typename }".to_owned(),
    ];
    // The refusal of a document that names a field: what nothing must tell apart.
    let refused = serde_json::to_value(schema().0.execute("{ me { id } }").await).unwrap();
    assert_eq!(
        refused["errors"][0]["extensions"],
        json!({ "code": "UNAUTHENTICATED" })
    );
    for document in &documents {
        let response = schema().0.execute(document.as_str()).await;
        let body = serde_json::to_value(&response).unwrap();
        assert_eq!(body, refused, "{document}");
        assert_eq!(body["data"], json!(null));
        assert_eq!(body["errors"].as_array().map(Vec::len), Some(1));
    }
    let named = async_graphql::Request::new("query A { __typename }")
        .operation_name("hunter2-correct-horse");
    let unparsed = async_graphql::Request::new("{ __typename ");
    for request in [named, unparsed] {
        let body = serde_json::to_value(schema().0.execute(request).await).unwrap();
        assert_eq!(body, refused);
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn api_007_a_signed_in_typo_gets_no_field_suggestion(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let token = hub.token().await;
    let response = hub
        .post(Some(&token), "{ me { usernam } }", json!({}))
        .await;
    let message = response["errors"][0]["message"].as_str().unwrap();
    assert!(message.contains("Unknown field"), "{response}");
    assert!(!message.contains("Did you mean"), "{response}");
}

/// A CORS preflight for `POST /graphql` from `origin`, as a web view sends it.
fn preflight(origin: &str) -> Request<Body> {
    Request::options("/graphql")
        .header("origin", origin)
        .header("access-control-request-method", "POST")
        .header(
            "access-control-request-headers",
            "authorization,content-type",
        )
        .body(Body::empty())
        .unwrap()
}

/// The `access-control-allow-origin` answer to `request`, if any.
async fn allowed_origin(request: Request<Body>) -> Option<String> {
    let (schema, pool, clock) = schema();
    let response = router(schema, pool, clock).oneshot(request).await.unwrap();
    response
        .headers()
        .get("access-control-allow-origin")
        .map(|value| value.to_str().unwrap().to_owned())
}

#[tokio::test]
async fn the_desktop_web_view_may_post_to_graphql() {
    for origin in anima_hub::CLIENT_ORIGINS {
        assert_eq!(
            allowed_origin(preflight(origin)).await.as_deref(),
            Some(origin)
        );
    }
}

#[tokio::test]
async fn another_origin_gets_no_cors_permission() {
    assert_eq!(allowed_origin(preflight("https://example.com")).await, None);
}
