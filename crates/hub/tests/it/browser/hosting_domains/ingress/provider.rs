//! H184: manual verification while no Cloudflare enrollment exists (H115 to H117). The keys, the
//! connection, the selected zone, the H116 receipt, the H117 preview and each refusal of the
//! provider modes are real Hub calls. No test calls a provider, reads a real token or changes DNS.
//! Keep these until a provider mode opens.

mod manual;

use axum::Router;

use super::{
    CONFIRM, Hub, INSPECT, PREPARE, PUBLIC, PgPool, Value, agent_key, browser_token, code,
    confirm_zone, confirmation, cookie, json, manual, post, prepare, set_operator, start,
    wildcard::{fixture_app, read},
};

const ZONE: &str = "example.test";

/// One real key with a confirmed manual zone, and the operator's signed-in browser.
struct Fixture {
    app: Router,
    browser: String,
    key: String,
    connection: Value,
}

async fn fixture(pool: &PgPool) -> Fixture {
    set_operator(pool).await;
    let hub = Hub::new(pool, start());
    let login = hub.token().await;
    let app = fixture_app(pool, Some("8.8.8.8"), true);
    let browser = cookie(&browser_token(&app).await);
    let (_, key) = agent_key(&hub, &login, "provider requester", true).await;
    let headers = [("origin", PUBLIC), ("cookie", browser.as_str())];
    let connection = confirm_zone(&app, &headers, &key, ZONE).await;
    Fixture {
        app,
        browser,
        key,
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
}
