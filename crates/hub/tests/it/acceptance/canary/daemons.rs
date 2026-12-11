//! A daemon enrolment code, its tokens, a renewal and pushes that quote them (MET-012, MET-013,
//! K8, LOG-007).

use axum::http::StatusCode;
use chrono::Utc;
use daemon_core::device_key::{HEADER, Proof, Subject};
use serde_json::{Value, json};

use super::{Secrets, edge::WholeHub};
use crate::daemon::signer::{Signer, offer};

const PVE_01: &str = "0190a000-0000-7000-8002-000000000001";

pub async fn enrol(hub: &WholeHub, token: &str, secrets: &mut Secrets) {
    let query = "mutation($id: ID!) { enrolDaemon(deviceId: $id) { code expiresAt } }";
    let made = hub.data(token, query, json!({ "id": PVE_01 })).await;
    let code = made["enrolDaemon"]["code"].as_str().unwrap().to_owned();
    secrets.keep("daemon-code", &code);

    // The daemon enrols with its key, so each later request is signed (K10 Section 15.5).
    let (key, offered) = offer(&Proof::Enrol { code: &code });
    let body = json!({ "code": code, "key": offered }).to_string();
    let enrolled = hub.post("/daemon/v1/enrol", &[], body.clone()).await;
    assert_eq!(enrolled.status, StatusCode::OK);
    let enrolled = enrolled.json();
    let daemon = token_of(&enrolled);
    secrets.keep("daemon-token", &daemon);
    let signer = Signer {
        key,
        device: PVE_01.parse().unwrap(),
        hub: enrolled["hub"].as_str().unwrap().parse().unwrap(),
    };
    let again = hub.post("/daemon/v1/enrol", &[], body).await;
    assert_eq!(again.status, StatusCode::UNAUTHORIZED, "a code enrols once");

    // A body that is not a batch, quoting the token: its parse error is never logged.
    let quoted = json!({ "device": PVE_01, "series": daemon, "points": [] }).to_string();
    let pushed = signed_post(hub, &signer, ("/daemon/v1/push", &daemon), quoted).await;
    assert_eq!(pushed.status, StatusCode::BAD_REQUEST, "a malformed batch");
    let renewed = signed_post(hub, &signer, ("/daemon/v1/renew", &daemon), "{}".to_owned()).await;
    assert_eq!(renewed.status, StatusCode::OK);
    let next = token_of(&renewed.json());
    secrets.keep("daemon-next-token", &next);
    let pushed = signed_post(hub, &signer, ("/daemon/v1/push", &next), "{}".to_owned()).await;
    assert_eq!(
        pushed.status,
        StatusCode::BAD_REQUEST,
        "the next token is accepted"
    );
}

/// `POST path` with the daemon token `token`, signed as the daemon signs.
async fn signed_post(
    hub: &WholeHub,
    signer: &Signer,
    (path, token): (&str, &str),
    body: String,
) -> super::edge::Answer {
    let bearer = format!("Bearer {token}");
    let signature = signer.header(path, Subject::Body(body.as_bytes()), Utc::now());
    let headers = [
        ("authorization", bearer.as_str()),
        (HEADER, signature.as_str()),
    ];
    hub.post(path, &headers, body).await
}

fn token_of(answer: &Value) -> String {
    answer["token"].as_str().unwrap().to_owned()
}
