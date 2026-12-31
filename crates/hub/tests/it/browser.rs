//! Browser sign-in through the hub's router at a public origin: the `__Host-anima` cookie and the
//! Origin check (D-3, D-4, SEC-002, API-003, WP-43 A-3 to A-8).

mod catalogue;
mod cookie;
mod dns_changes;
mod hosting;
mod hosting_domains;
mod rotation;
mod routes;
#[cfg(unix)]
mod routes_guards;
mod sign_in;
mod sign_out;
pub(crate) mod socket;
mod table;

use std::{net::SocketAddr, sync::Arc};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::{access::PublicOrigin, events::Bus},
    router_at,
    schema::build_schema,
};
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt as _;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use sqlx::PgPool;
use tower::ServiceExt as _;

use crate::hub::{CLIENT, PASSWORD, USERNAME, dependencies};

pub(crate) const PUBLIC: &str = "https://hub.anima.ing";

pub(crate) const SIGN_IN: &str = "mutation($input: LoginInput!) { \
    signInBrowser(input: $input) { expiresAt operator { username totpEnabled } } }";

fn browser_hub(pool: &PgPool, now: DateTime<Utc>) -> Router {
    browser_hub_with_schema_clock(pool, now, Arc::new(FixedClock(now)))
}

fn browser_hub_with_schema_clock(
    pool: &PgPool,
    now: DateTime<Utc>,
    schema_clock: Arc<dyn Clock>,
) -> Router {
    let schema = build_schema(dependencies(pool, schema_clock, Bus::new(16)));
    router_at(
        schema,
        pool.clone(),
        Arc::new(FixedClock(now)),
        PublicOrigin::new(PUBLIC.to_owned()),
    )
}

pub(crate) struct Answer {
    headers: HeaderMap,
    body: String,
}

impl Answer {
    pub(crate) fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap()
    }

    fn set_cookies(&self) -> Vec<String> {
        let values = self.headers.get_all(header::SET_COOKIE).iter();
        values
            .map(|value| value.to_str().unwrap().to_owned())
            .collect()
    }

    pub(crate) fn token(&self) -> String {
        let [cookie] = self.set_cookies().try_into().expect("one Set-Cookie");
        let value = cookie.strip_prefix("__Host-anima=").expect("the cookie");
        value.split(';').next().unwrap().to_owned()
    }
}

pub(crate) async fn post(
    router: &Router,
    headers: &[(&str, &str)],
    query: &str,
    variables: Value,
) -> Answer {
    let body = json!({ "query": query, "variables": variables }).to_string();
    let mut request = Request::post("/graphql").header(header::CONTENT_TYPE, "application/json");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let mut request = request.body(Body::from(body)).unwrap();
    let peer: SocketAddr = format!("{CLIENT}:50000").parse().unwrap();
    request
        .extensions_mut()
        .insert(axum::extract::ConnectInfo(peer));
    let response = router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(bytes.to_vec()).unwrap();
    Answer { headers, body }
}

async fn sign_in_with(router: &Router, headers: &[(&str, &str)], password: &str) -> Answer {
    let input = json!({ "input": { "username": USERNAME, "password": password } });
    post(router, headers, SIGN_IN, input).await
}

async fn browser_token(router: &Router) -> String {
    let answer = sign_in_with(router, &[("origin", PUBLIC)], PASSWORD).await;
    assert!(
        answer.json()["data"]["signInBrowser"].is_object(),
        "{}",
        answer.body
    );
    answer.token()
}

pub(crate) fn cookie(token: &str) -> String {
    format!("__Host-anima={token}")
}

async fn me(router: &Router, headers: &[(&str, &str)]) -> Result<String, String> {
    let answer = post(router, headers, "{ me { username } }", json!({}))
        .await
        .json();
    match answer["data"]["me"]["username"].as_str() {
        Some(name) => Ok(name.to_owned()),
        None => Err(answer["errors"][0]["extensions"]["code"]
            .as_str()
            .unwrap()
            .to_owned()),
    }
}

fn hash(token: &str) -> Vec<u8> {
    Sha256::digest(URL_SAFE_NO_PAD.decode(token).unwrap()).to_vec()
}
