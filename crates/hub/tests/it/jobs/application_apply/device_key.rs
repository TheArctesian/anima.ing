//! The row of task W7 (R-750; K10 Sections 15.5, 15.6 and 15.8): a request with the
//! correct daemon token and no signature, or the signature of a different device, gets no item
//! and no secret; a device with no `confirmed` key gets nothing that needs one.

use anima_hub::fleet::events::Actor;
use axum::{
    body::Body,
    http::{HeaderValue, Request, StatusCode, header},
};
use daemon_core::device_key::{HEADER, Subject};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{COMPOSE, enqueue, fetch_for, hosting, preparing, released};
use crate::daemon::{
    harness::{DOCKER_HOST, PERMITTED, PVE_01},
    signer::{Signer, Unsigned},
};
use crate::jobs::{Work, report_of};

/// How a test request is signed.
enum Signed<'a> {
    /// With no `Anima-Signature`: a thief with the token alone.
    Not,
    /// By the key of a different device.
    By(&'a Signer),
}

/// `POST /work/v1/<route>` with `token`, signed as `signed` says.
async fn post(
    work: &Work,
    (route, token): (&str, &str),
    body: &Value,
    signed: &Signed<'_>,
) -> (StatusCode, Value) {
    let path = format!("/work/v1/{route}");
    let text = body.to_string();
    let mut request = Request::post(&path)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(text.clone()))
        .unwrap();
    match signed {
        Signed::Not => {
            request.extensions_mut().insert(Unsigned);
        }
        Signed::By(other) => {
            let value = other.header(&path, Subject::Body(text.as_bytes()), work.now());
            request
                .headers_mut()
                .insert(HEADER, HeaderValue::from_str(&value).unwrap());
        }
    }
    let (status, text) = work.daemons.send(request, PERMITTED).await;
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

fn refused() -> (StatusCode, Value) {
    (
        StatusCode::UNAUTHORIZED,
        json!({ "error": "SIGNATURE_REFUSED" }),
    )
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn w7_the_token_alone_or_with_another_devices_signature_gets_no_item_and_no_secret(
    pool: PgPool,
) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let other = work.daemons.token_for(DOCKER_HOST).await;
    let thief = work.daemons.signers.of(&other).unwrap();
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let claim = hosting(PVE_01, &json!([]));

    for signed in [Signed::Not, Signed::By(&thief)] {
        assert_eq!(
            post(&work, ("claim", &daemon), &claim, &signed).await,
            refused()
        );
    }
    let (status, item) = work.claim(&daemon, &claim).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    preparing(&work, &daemon, &item).await;
    let compose = fetch_for(&item, "compose_file");
    let report = report_of(&item, "preparing");

    for signed in [Signed::Not, Signed::By(&thief)] {
        assert_eq!(
            post(&work, ("secret", &daemon), &compose, &signed).await,
            refused()
        );
        assert_eq!(
            post(&work, ("report", &daemon), &report, &signed).await,
            refused()
        );
    }
    released(&work, &daemon, &compose, COMPOSE).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn w7_a_signed_request_sent_again_is_refused(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let own = work.daemons.signers.of(&daemon).unwrap();
    let claim = hosting(PVE_01, &json!([]));
    let path = "/work/v1/claim";
    let text = claim.to_string();
    let signature = own.header(path, Subject::Body(text.as_bytes()), work.now());
    let send = || async {
        let request = Request::post(path)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, format!("Bearer {daemon}"))
            .header(HEADER, signature.as_str())
            .body(Body::from(text.clone()))
            .unwrap();
        work.daemons.send(request, PERMITTED).await.0
    };

    assert_eq!(send().await, StatusCode::NO_CONTENT);
    assert_eq!(send().await, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn w7_a_daemon_with_no_confirmed_key_gets_no_item_and_no_secret(pool: PgPool) {
    let work = Work::new(&pool).await;
    let code = work.daemons.code_for(PVE_01).await;
    let (status, text) = work
        .daemons
        .enrol_body(json!({ "code": code }).to_string(), PERMITTED)
        .await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let keyless: Value = serde_json::from_str(&text).unwrap();
    let keyless = keyless["token"].as_str().unwrap();
    let job = enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let asked = json!({ "id": job.id, "attempt": 1, "purpose": "compose_file" });
    let report = json!({ "id": job.id, "attempt": 1, "state": "preparing", "result": null });

    let claimed = work.claim(keyless, &hosting(PVE_01, &json!([]))).await;
    let secret = work.post("secret", Some(keyless), &asked).await;
    let reported = work.report(keyless, &report).await;

    assert_eq!(claimed.0, StatusCode::NO_CONTENT);
    assert_eq!(
        secret,
        (StatusCode::CONFLICT, json!({ "error": "SECRET_REFUSED" }))
    );
    assert_eq!(
        reported,
        (StatusCode::CONFLICT, json!({ "error": "NOT_HOLDER" }))
    );
}
