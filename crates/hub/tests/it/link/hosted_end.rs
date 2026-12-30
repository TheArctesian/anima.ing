//! The end of the browser session of a hosted hub (hosted-mode.md HMD-061, HMD-062; SF-236,
//! SF-239): the gateway ends a session with the ticket that it traded for it, a new sign-in ends
//! the session that the browser had, and only what a person does keeps a session from its end.

use std::sync::{Arc, Mutex};

use axum::Router;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    control::{code, written},
    hosted_browser::{SIGN_IN_CALL, post, set_cookie, ticket},
    hosted_origin::{Moving, OWN, OWN_HOST, SIBLING, fixed, hub_at, me, signed_in},
};
use crate::{
    browser::socket::{FORBIDDEN, ack, init, open, receive, serve_at},
    hub::start,
};

const END_CALL: &str = "mutation($t: String!) { endHostedBrowserSession(ticket: $t) }";
const FROM_THE_DOOR: [(&str, &str); 2] = [("origin", OWN), ("host", OWN_HOST)];

/// A browser that the gateway signed in: the ticket it traded, and the `Cookie` header. The trade
/// carries `cookie`, the one that the browser had.
async fn enter(hub: &Router, had: Option<&str>) -> (String, String) {
    let ticket = ticket(hub).await;
    let mut from = FROM_THE_DOOR.to_vec();
    from.extend(had.map(|cookie| ("cookie", cookie)));
    let (headers, answer) = post(hub, &from, SIGN_IN_CALL, json!({ "t": ticket })).await;
    assert!(answer["errors"].is_null(), "{answer}");
    let cookie = set_cookie(&headers).expect("a cookie");
    (ticket, cookie.split(';').next().unwrap().to_owned())
}

async fn end(hub: &Router, from: &[(&str, &str)], ticket: &str) -> Value {
    post(hub, from, END_CALL, json!({ "t": ticket })).await.1
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hmd_062_the_gateway_ends_the_one_session_that_it_traded_the_ticket_for(pool: PgPool) {
    let (hub, _link) = hub_at(&pool, Some(OWN), fixed()).await;
    let (traded, first) = enter(&hub, None).await;
    let (_, second) = enter(&hub, None).await;

    let answer = end(&hub, &FROM_THE_DOOR, &traded).await;
    assert_eq!(answer["data"]["endHostedBrowserSession"], true, "{answer}");
    assert_eq!(code(&me(&hub, &first).await), "UNAUTHENTICATED");
    let other = me(&hub, &second).await;
    assert!(other["errors"].is_null(), "another browser stays: {other}");

    let again = end(&hub, &FROM_THE_DOOR, &traded).await;
    assert_eq!(again["data"]["endHostedBrowserSession"], false, "{again}");
    let stored = written(&pool).await;
    assert!(!stored.contains(&traded), "no ticket in an entry (LOG-007)");
    let sign_outs: i64 =
        sqlx::query_scalar("select count(*) from events.audit_log where action = 'logout'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(sign_outs, 1, "one sign-out in the audit trail");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hmd_062_only_a_traded_ticket_from_the_hubs_own_origin_ends_a_session(pool: PgPool) {
    let (hub, _link) = hub_at(&pool, Some(OWN), fixed()).await;
    let (traded, cookie) = enter(&hub, None).await;
    let open = ticket(&hub).await;

    for wrong in [open.as_str(), "", "a-guess"] {
        let answer = end(&hub, &FROM_THE_DOOR, wrong).await;
        assert_eq!(answer["data"]["endHostedBrowserSession"], false, "{answer}");
    }
    let foreign = end(&hub, &[("origin", SIBLING), ("host", OWN_HOST)], &traded).await;
    assert_eq!(foreign, Value::Null, "a bare 403");
    let no_origin = end(&hub, &[("host", OWN_HOST)], &traded).await;
    assert_eq!(code(&no_origin), "FORBIDDEN", "{no_origin}");
    assert!(me(&hub, &cookie).await["errors"].is_null());
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn sec_002_a_new_sign_in_ends_the_session_that_the_browser_had(pool: PgPool) {
    let (hub, _link) = hub_at(&pool, Some(OWN), fixed()).await;
    let (_, before) = enter(&hub, None).await;
    let (_, other) = enter(&hub, None).await;
    let (_, now) = enter(&hub, Some(&before)).await;

    assert_eq!(code(&me(&hub, &before).await), "UNAUTHENTICATED");
    assert!(me(&hub, &now).await["errors"].is_null());
    assert!(
        me(&hub, &other).await["errors"].is_null(),
        "another browser"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hmd_062_what_the_page_asks_by_itself_is_no_use_of_the_session(pool: PgPool) {
    let clock = Arc::new(Moving(Mutex::new(start())));
    let (hub, _link) = hub_at(&pool, Some(OWN), clock.clone()).await;
    let cookie = signed_in(&hub, OWN, OWN_HOST).await.expect("a cookie");
    let asks = async |attended: &str| {
        let from = [
            ("origin", OWN),
            ("host", OWN_HOST),
            ("cookie", cookie.as_str()),
            ("anima-attended", attended),
        ];
        post(&hub, &from, "{ me { username } }", json!({})).await.1
    };
    clock.pass(TimeDelta::minutes(20));
    assert!(asks("yes").await["errors"].is_null(), "a person is there");
    for _ in 0..2 {
        clock.pass(TimeDelta::minutes(14));
        assert!(asks("no").await["errors"].is_null(), "it still answers");
    }
    clock.pass(TimeDelta::minutes(2));
    assert_eq!(code(&asks("no").await), "UNAUTHENTICATED", "30 minutes");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hmd_062_an_open_socket_is_no_use_and_ends_with_its_session(pool: PgPool) {
    let clock = Arc::new(Moving(Mutex::new(start())));
    let (hub, _link) = hub_at(&pool, Some(OWN), clock.clone()).await;
    let cookie = signed_in(&hub, OWN, OWN_HOST).await.expect("a cookie");
    let served = serve_at(&pool, clock.clone(), OWN).await;
    let from = [("origin", OWN), ("cookie", cookie.as_str())];

    let mut watched = open(served.addr, &from).await;
    assert_eq!(init(&mut watched, Value::Null).await, Ok(ack()));
    clock.pass(TimeDelta::minutes(29));
    // Longer than two checks of the lease, each of which counted as use before SF-239.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let mut again = open(served.addr, &from).await;
    assert_eq!(init(&mut again, Value::Null).await, Ok(ack()), "it is open");
    clock.pass(TimeDelta::minutes(1));
    assert_eq!(receive(&mut watched).await, FORBIDDEN);
    assert_eq!(receive(&mut again).await, FORBIDDEN);
    assert_eq!(code(&me(&hub, &cookie).await), "UNAUTHENTICATED");
}
