//! The key of a device at the hub (K10 Sections 15.4, 15.7 and 15.8; K8 Section 12;
//! R-750, R-813): the route `POST /daemon/v1/device-key`, the first 7 days, and the
//! rotation with a renewal.

use std::sync::Arc;

use anima_hub::clock::Clock as _;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::TimeDelta;
use daemon_core::{
    device_key::{FileKey, Proof},
    wire::KeyOffer,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

mod managed_code;
mod operator;

use super::{
    harness::{Daemons, PERMITTED, PVE_01, refusal},
    signer::{self, Signer, Unsigned},
};

/// A token of an enrolment that gave no key, as a daemon before task W7 enrols, and the hub.
async fn keyless(daemons: &Daemons, device: &str) -> (String, Uuid) {
    let code = daemons.code_for(device).await;
    let body = json!({ "code": code }).to_string();
    let (status, text) = daemons.enrol_body(body, PERMITTED).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let enrolled: Value = serde_json::from_str(&text).unwrap();
    let hub = enrolled["hub"].as_str().unwrap().parse().unwrap();
    (enrolled["token"].as_str().unwrap().to_owned(), hub)
}

/// The device as a daemon that enrolled before task W7, `days` after the hub first started
/// with task W7.
async fn before_keys(pool: &PgPool, daemons: &Daemons, days: i64) {
    sqlx::query("UPDATE metrics.daemons SET before_keys = true WHERE device_id = $1::uuid")
        .bind(PVE_01)
        .execute(pool)
        .await
        .unwrap();
    since(pool, daemons, days).await;
}

/// The hub as if it first started with task W7 `days` ago.
async fn since(pool: &PgPool, daemons: &Daemons, days: i64) {
    sqlx::query("UPDATE metrics.hub_identity SET keys_since = $1")
        .bind(daemons.clock.now() - TimeDelta::days(days))
        .execute(pool)
        .await
        .unwrap();
}

/// `POST /daemon/v1/device-key` with a new key of `device`; the answer and the key.
async fn offered(
    daemons: &Daemons,
    token: &str,
    hub: Uuid,
    unsigned: bool,
) -> ((StatusCode, String), Arc<FileKey>) {
    let device: Uuid = PVE_01.parse().unwrap();
    let (key, offer) = signer::offer(&Proof::Add { device, hub });
    let body = json!({ "device": device, "key": offer }).to_string();
    let mut request = Request::post("/daemon/v1/device-key")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(body))
        .unwrap();
    if unsigned {
        request.extensions_mut().insert(Unsigned);
    }
    (daemons.send(request, PERMITTED).await, key)
}

fn state(answer: &(StatusCode, String)) -> String {
    assert_eq!(answer.0, StatusCode::OK, "{}", answer.1);
    let state: Value = serde_json::from_str(&answer.1).unwrap();
    state["state"].as_str().unwrap().to_owned()
}

fn signature_refused() -> (StatusCode, String) {
    (StatusCode::UNAUTHORIZED, refusal("SIGNATURE_REFUSED"))
}

async fn keep(daemons: &Daemons, token: &str, (key, hub): (Arc<FileKey>, Uuid)) {
    let device = PVE_01.parse().unwrap();
    daemons.signers.keep(token, Signer { key, device, hub });
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn w7_the_first_key_of_a_device_before_w7_is_confirmed_in_the_first_7_days(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let (token, hub) = keyless(&daemons, PVE_01).await;
    before_keys(&pool, &daemons, 6).await;
    assert_eq!(daemons.renew(&token).await, signature_refused());

    let (answer, key) = offered(&daemons, &token, hub, false).await;

    assert_eq!(state(&answer), "confirmed");
    keep(&daemons, &token, (key, hub)).await;
    assert_eq!(daemons.renew(&token).await.0, StatusCode::OK);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn w7_a_first_key_after_the_7_days_waits_for_the_operator(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let (token, hub) = keyless(&daemons, PVE_01).await;
    before_keys(&pool, &daemons, 8).await;

    let (late, key) = offered(&daemons, &token, hub, false).await;

    assert_eq!(state(&late), "waiting");
    keep(&daemons, &token, (key, hub)).await;
    assert_eq!(daemons.renew(&token).await, signature_refused());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn w7_the_first_key_of_a_device_enrolled_since_w7_waits_for_the_operator(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let (token, hub) = keyless(&daemons, PVE_01).await;
    since(&pool, &daemons, 1).await;

    let (later, _) = offered(&daemons, &token, hub, false).await;

    assert_eq!(state(&later), "waiting");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn w7_a_key_after_a_loss_comes_with_the_token_alone_and_waits_for_the_operator(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let token = daemons.token_for(PVE_01).await;
    let confirmed = daemons.signers.of(&token).unwrap();

    let (alone, lost) = offered(&daemons, &token, confirmed.hub, true).await;

    assert_eq!(state(&alone), "waiting");
    keep(&daemons, &token, (lost, confirmed.hub)).await;
    assert_eq!(daemons.renew(&token).await, signature_refused());
    daemons.signers.keep(&token, confirmed);
    assert_eq!(daemons.renew(&token).await.0, StatusCode::OK);
}

/// `POST /daemon/v1/renew` with the next key `offer`, signed by the current key.
async fn renewed_with(daemons: &Daemons, token: &str, offer: &KeyOffer) -> String {
    let body = json!({ "key": offer }).to_string();
    let (status, text) = daemons
        .renew_raw(Some(&format!("Bearer {token}")), body, PERMITTED)
        .await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let renewed: Value = serde_json::from_str(&text).unwrap();
    renewed["token"].as_str().unwrap().to_owned()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn w7_the_first_use_of_the_renewed_token_confirms_the_key_of_the_renewal(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let first = daemons.token_for(PVE_01).await;
    let old = daemons.signers.of(&first).unwrap();
    let proof = Proof::Renew {
        device: old.device,
        hub: old.hub,
    };
    let (key, offer) = signer::offer(&proof);
    let next = renewed_with(&daemons, &first, &offer).await;
    let mut wrong = offer.clone();
    wrong.proof = old.key.sign(&proof.text()).unwrap();
    let wrong_body = json!({ "key": wrong }).to_string();
    let bearer = format!("Bearer {first}");
    assert_eq!(
        daemons
            .renew_raw(Some(&bearer), wrong_body, PERMITTED)
            .await,
        signature_refused()
    );

    daemons.signers.keep(&next, old.clone());
    assert_eq!(daemons.renew(&next).await, signature_refused());
    keep(&daemons, &next, (key, old.hub)).await;
    assert_eq!(daemons.renew(&next).await.0, StatusCode::OK);
    assert_eq!(
        daemons.renew(&first).await,
        (StatusCode::UNAUTHORIZED, refusal("TOKEN_REFUSED"))
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn w7_a_wrong_proof_at_the_enrolment_is_refused_and_uses_the_code(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let code = daemons.code_for(PVE_01).await;
    let (_, offer) = signer::offer(&Proof::Enrol { code: "another" });
    let body = json!({ "code": code, "key": offer }).to_string();

    let wrong = daemons.enrol_body(body, PERMITTED).await;
    let again = daemons.enrol(&code).await;

    let refused = (StatusCode::UNAUTHORIZED, refusal("ENROLMENT_REFUSED"));
    assert_eq!(wrong.0, refused.0, "{}", wrong.1);
    assert_eq!(again.0, refused.0, "{}", again.1);
}
