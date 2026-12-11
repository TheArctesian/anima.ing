//! The fixed answers of the loopback GitHub: scripted bodies, broken streams, images and the
//! defaults that a test does not script.

use axum::{
    body::{Body, Bytes},
    http::{Method, StatusCode, Uri, header},
    response::Response,
};
use serde_json::json;

pub(super) fn respond(status: u16, headers: &[(&'static str, String)], body: String) -> Response {
    let mut response = Response::builder().status(StatusCode::from_u16(status).unwrap());
    for (name, value) in headers {
        response = response.header(*name, value);
    }
    response
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

pub(super) fn endless() -> Response {
    let chunk = Bytes::from(vec![b' '; 64 * 1024]);
    let chunks = futures_util::stream::repeat_with(move || Ok::<_, std::io::Error>(chunk.clone()));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from_stream(chunks))
        .unwrap()
}

pub(super) fn dropped() -> Response {
    let chunks = futures_util::stream::iter([
        Ok::<_, std::io::Error>(Bytes::from_static(b"{\"partial\":")),
        Err(std::io::Error::other("dropped")),
    ]);
    Response::builder()
        .status(StatusCode::CREATED)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from_stream(chunks))
        .unwrap()
}

/// The bytes as an image host serves them; the type it claims is not what the hub trusts.
pub(super) fn image(bytes: Vec<u8>) -> Response {
    Response::builder()
        .header(header::CONTENT_TYPE, "image/png")
        .body(Body::from(bytes))
        .unwrap()
}

/// What GitHub answers when a test scripts nothing else: a minted token, an empty history, and
/// no custom social preview (PRO-074).
pub(super) fn github_default(
    method: &Method,
    uri: &Uri,
    (mint_status, token): (u16, &str),
) -> Option<Response> {
    if method == Method::POST && uri.path() == "/graphql" {
        let body = json!({ "data": { "nodes": [] } });
        return Some(respond(200, &[], body.to_string()));
    }
    if method == Method::POST && uri.path().starts_with("/app/installations/") {
        let body = json!({ "token": token, "expires_at": "2099-01-01T00:00:00Z" });
        return Some(respond(mint_status, &[], body.to_string()));
    }
    let history = method == Method::GET
        && uri.path().ends_with("/commits")
        && uri
            .query()
            .is_some_and(|query| query.split('&').any(|pair| pair == "per_page=1"));
    history.then(|| respond(409, &[], "{}".to_owned()))
}
