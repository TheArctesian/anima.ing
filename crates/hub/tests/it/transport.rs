//! Where a token may travel over HTTP: the `Authorization` header, never a URL query (K7
//! "Authentication transport", R-020, SEC-002). `events/socket.rs` holds the WebSocket's rule.

pub(crate) mod postgres;
pub(crate) mod process;

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use serde_json::Value;
use sqlx::PgPool;

use crate::hub::{Hub, USERNAME, set_operator, start};

const ME: &str = r#"{"query":"{ me { username } }"}"#;

fn me(uri: &str, authorization: Option<&str>) -> Request<Body> {
    let mut request = Request::post(uri).header(header::CONTENT_TYPE, "application/json");
    if let Some(value) = authorization {
        request = request.header(header::AUTHORIZATION, value);
    }
    request.body(Body::from(ME)).unwrap()
}

async fn answer(hub: &Hub, request: Request<Body>) -> Value {
    let (status, text) = hub.send(request).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    serde_json::from_str(&text).unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn sec_002_r_020_http_takes_the_token_only_from_a_bearer_header(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let token = hub.token().await;

    let valid = answer(&hub, me("/graphql", Some(&format!("Bearer {token}")))).await;
    assert_eq!(valid["data"]["me"]["username"], USERNAME);
    for refused in [
        me("/graphql", None),
        me("/graphql", Some(&format!("Basic {token}"))),
        me("/graphql", Some(&token)),
        me(&format!("/graphql?token={token}"), None),
        me(&format!("/graphql?authorization=Bearer%20{token}"), None),
    ] {
        let response = answer(&hub, refused).await;
        assert_eq!(
            response["errors"][0]["extensions"]["code"], "UNAUTHENTICATED",
            "{response}"
        );
    }
}
