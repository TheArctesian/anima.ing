//! H184: provider evidence and rotation before a Cloudflare enrollment (H115 to H117).
//!
//! Most tests here exercise a MODEL of the proposed review, not Hub code. The model is in
//! `review.rs`, its synthetic evidence in `attestation.rs` and its disposable schema in
//! `provider_evidence.sql`. Section 6 of `docs/research/hosting/h184-provider-evidence.md` gives
//! each assumption. The keys, the connection, the selected zone, the H116 receipt, the H117 preview
//! and each refusal of the provider modes are real Hub calls. No test calls a provider, reads a real
//! token or changes DNS. Delete the model, its fixture and the model tests when the tests of a real
//! provider enrollment land (T2 of the record). Keep the real-path part of `manual.rs` until a
//! provider mode opens. A test case that depends on an open decision says which in a comment.

mod attestation;
mod broad;
mod checks;
mod incomplete;
mod manual;
mod replay;
mod review;
mod rotation;

use axum::Router;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{
    CONFIRM, Hub, INSPECT, PREPARE, PUBLIC, PgPool, Value, agent_key, browser_token, code,
    confirm_zone, confirmation, cookie, json, manual, post, prepare, set_operator, start,
    wildcard::{fixture_app, read},
};
use attestation::{Attestation, Verifier, bind};
use review::{Mode, Review};

const ZONE: &str = "example.test";

/// One real key with a confirmed manual zone, and the operator's signed-in browser.
struct Fixture {
    hub: Hub,
    login: String,
    app: Router,
    browser: String,
    key: String,
    key_id: Uuid,
    connection: Value,
    connection_id: Uuid,
}

async fn fixture(pool: &PgPool) -> Fixture {
    set_operator(pool).await;
    let hub = Hub::new(pool, start());
    let login = hub.token().await;
    let app = fixture_app(pool, Some("8.8.8.8"), true);
    let browser = cookie(&browser_token(&app).await);
    let (key_id, key) = agent_key(&hub, &login, "provider requester", true).await;
    let headers = [("origin", PUBLIC), ("cookie", browser.as_str())];
    let connection = confirm_zone(&app, &headers, &key, ZONE).await;
    Fixture {
        hub,
        login,
        app,
        browser,
        key,
        key_id: key_id.parse().unwrap(),
        connection_id: connection.as_str().unwrap().parse().unwrap(),
        connection,
    }
}

impl Fixture {
    pub fn app(&self) -> &Router {
        &self.app
    }

    pub fn headers(&self) -> [(&str, &str); 2] {
        [("origin", PUBLIC), ("cookie", self.browser.as_str())]
    }

    /// The browser confirms the manual ingress revision after `expected`. Returns its H116 receipt.
    pub async fn confirm_ingress(&self, expected: Option<i32>) -> Value {
        let proposal = prepare(&self.app, &self.key, &self.connection, expected).await;
        let confirmed = post(&self.app, &self.headers(), CONFIRM, confirmation(&proposal))
            .await
            .json();
        let receipt = confirmed["data"]["selectHostingDomainIngress"].clone();
        assert_eq!(
            receipt["revision"],
            expected.unwrap_or(0) + 1,
            "{confirmed}"
        );
        receipt
    }

    /// The real H117 preview of the ingress revision, as the requester key reads it.
    pub async fn preview(&self, revision: i32) -> Value {
        read(&self.app, &self.key, &self.connection, revision).await
    }

    pub async fn revoke(&self) {
        let answer = self
            .hub
            .post(
                Some(&self.login),
                "mutation($id: ID!) { revokeApiKey(id: $id) }",
                json!({ "id": self.key_id }),
            )
            .await;
        assert_eq!(
            answer["data"]["revokeApiKey"],
            json!(self.key_id),
            "{answer}"
        );
    }
}

/// A model review that pins one verifier, with the connection's first credential revision.
async fn enrolled<'a>(
    pool: &'a PgPool,
    hub: &Fixture,
    mode: Mode,
    verifier: &Verifier,
) -> Review<'a> {
    let review = Review::new(pool, vec![verifier.public()]);
    assert_eq!(review.rotate(hub.connection_id, mode, start()).await, 1);
    review
}

/// A complete narrow attestation for a fresh challenge, bound to the staged credential. The
/// operator gives the same synthetic credential to the verifier and to the Hub.
async fn challenged(
    review: &Review<'_>,
    hub: &Fixture,
    revision: i32,
    at: DateTime<Utc>,
) -> Attestation {
    let challenge = review
        .challenge(hub.connection_id, hub.key_id, at)
        .await
        .unwrap();
    let secret = review.staged(hub.connection_id).await;
    let mut evidence = Attestation::narrow(challenge, revision, ZONE, at);
    evidence.credential = Some(bind(challenge, &secret));
    evidence
}
