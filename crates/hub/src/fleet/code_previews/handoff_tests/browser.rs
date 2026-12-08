//! Browser requests carrying a redeemed preview cookie.

use axum::{
    body::{Body, to_bytes},
    http::{StatusCode, header},
};
use tower::ServiceExt as _;

use super::super::COOKIE;
use super::{APP_ORIGIN, App};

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
