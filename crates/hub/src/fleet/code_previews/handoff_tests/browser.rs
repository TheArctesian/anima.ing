//! Preview launch documents and requests carrying a redeemed browser cookie.

use axum::{
    body::{Body, to_bytes},
    http::{StatusCode, header},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sha2::{Digest as _, Sha256};
use tower::ServiceExt as _;

use super::super::COOKIE;
use super::{APP_ORIGIN, App, preview_router};

// Both documents rely on an inline script. If the served policy does not
// match its bytes the browser can leave the person on “Opening preview”.
async fn opening_document(response: axum::response::Response) -> String {
    assert_eq!(response.status(), StatusCode::OK);
    let (parts, body) = response.into_parts();
    assert_eq!(
        parts.headers[header::CONTENT_TYPE],
        "text/html; charset=utf-8"
    );
    assert_eq!(parts.headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(parts.headers[header::REFERRER_POLICY], "no-referrer");
    let body = to_bytes(body, 8192).await.unwrap();
    let html = String::from_utf8(body.to_vec()).unwrap();
    assert!(html.contains("<title>Opening preview</title>"));
    let script = html
        .split_once("<script>")
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    let hash = STANDARD.encode(Sha256::digest(script.as_bytes()));
    let policy = parts.headers[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap();
    let allowed = format!("script-src 'sha256-{hash}'");
    assert!(policy.split(';').any(|rule| rule.trim() == allowed));
    html
}

#[tokio::test]
async fn preview_launch_shows_progress_without_a_session_or_a_workspace_connection() {
    let pool = sqlx::PgPool::connect_lazy("postgres://anima@127.0.0.1:9/never").unwrap();
    let folder = tempfile::tempdir().unwrap();
    let app = preview_router(&pool, folder.path().join("unused"), uuid::Uuid::now_v7());
    let request = axum::http::Request::get("/.anima/connect")
        .header(header::HOST, &app.host)
        .body(Body::empty())
        .unwrap();
    let response = app.router.oneshot(request).await.unwrap();
    assert!(!response.headers().contains_key(header::SET_COOKIE));
    let html = opening_document(response).await;
    let body = html.split_once("<body>").unwrap().1;
    let progress = body.split_once("<script>").unwrap().0;
    assert_eq!(progress.trim(), "Opening preview…");
}

pub(super) async fn check_browser(app: &App, ticket: &str) -> String {
    let handoff = axum::http::Request::post("/.anima/handoff")
        .header(header::HOST, &app.host)
        .header(header::ORIGIN, APP_ORIGIN)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(format!("token={ticket}")))
        .unwrap();
    let response = app.router.clone().oneshot(handoff).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    for attribute in ["Path=/", "Secure", "HttpOnly", "SameSite=Strict"] {
        assert!(set_cookie.split(';').any(|part| part.trim() == attribute));
    }
    let cookie = set_cookie.split(';').next().unwrap().to_owned();
    assert!(cookie.starts_with(COOKIE));
    let html = opening_document(response).await;
    assert!(!html.contains(ticket));
    let (_, value) = cookie.split_once('=').unwrap();
    assert!(!html.contains(value));
    let fallback = html
        .split_once("<noscript>")
        .unwrap()
        .1
        .split_once("</noscript>")
        .unwrap()
        .0;
    let link = fallback.split_once("<a ").unwrap().1;
    let (attributes, label) = link.split_once('>').unwrap();
    let destination = attributes
        .split_whitespace()
        .find_map(|field| field.strip_prefix("href="))
        .unwrap();
    assert_eq!(destination.trim_matches(['"', '\'']), "/");
    assert_eq!(label.split_once("</a>").unwrap().0.trim(), "Open preview");
    let response = browse(app, &cookie).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(response.into_body(), 256).await.unwrap(),
        "workspace response"
    );
    cookie
}

pub(super) async fn browse(app: &App, cookie: &str) -> axum::response::Response {
    let request = axum::http::Request::get("/public")
        .header(header::HOST, &app.host)
        .header(header::COOKIE, format!("{cookie}; app_session=fixture"))
        .body(Body::empty())
        .unwrap();
    app.router.clone().oneshot(request).await.unwrap()
}
