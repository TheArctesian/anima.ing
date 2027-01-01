use std::sync::{Arc, Mutex};

use anima_hub::{
    clock::Clock,
    fleet::{access::PublicOrigin, events::Bus},
    router_at,
    schema::{Dependencies, build_schema},
};
use axum::{Router, body::Body, http::Request};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::cloudflare::{FakeCloudflare, TOKEN, ZONE};
use crate::{
    browser,
    hub::{Hub, PASSWORD, USERNAME, dependencies, start},
    link::control::signed_in_hub,
    totp::enrol,
};

const CHANGE: &str = "id action state digest fault before { kind name value } \
    after { kind name value ttl proxied }";

/// A clock that a test moves.
struct Hand(Mutex<DateTime<Utc>>);

impl Clock for Hand {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// A hub with one account at Cloudflare to connect.
pub struct Yard {
    pub hub: Hub,
    pub token: String,
    pub cloudflare: Arc<FakeCloudflare>,
    hand: Arc<Hand>,
    secret: Vec<u8>,
    /// The same hub at its public address, and the cookie of a person in a browser there.
    page: (Router, String),
}

impl Yard {
    pub async fn new(pool: &PgPool) -> Self {
        let cloudflare = Arc::new(FakeCloudflare::default());
        let hand = Arc::new(Hand(Mutex::new(start())));
        let secret = enrol(pool).await;
        let parts = || Dependencies {
            cloud_caller: cloudflare.clone(),
            ..dependencies(pool, hand.clone(), Bus::new(16))
        };
        let (hub, token) = signed_in_hub(pool, parts(), &secret).await;
        let origin = PublicOrigin::new(browser::PUBLIC.to_owned());
        let router = router_at(build_schema(parts()), pool.clone(), hand.clone(), origin);
        let next = crate::totp::code(&secret, start() + TimeDelta::seconds(30));
        let input = json!({ "username": USERNAME, "password": PASSWORD, "totpCode": next });
        let from = [("origin", browser::PUBLIC)];
        let signed =
            browser::post(&router, &from, browser::SIGN_IN, json!({ "input": input })).await;
        let page = (router, browser::cookie(&signed.token()));
        Self {
            hub,
            token,
            cloudflare,
            hand,
            secret,
            page,
        }
    }

    pub fn later(&self, minutes: i64) {
        *self.hand.0.lock().unwrap() += TimeDelta::minutes(minutes);
    }

    pub async fn ask(&self, query: &str, variables: Value) -> Value {
        self.hub.post(Some(&self.token), query, variables).await
    }

    pub async fn connect(&self, who: &str, value: &str) -> Value {
        let query = "mutation($i: ConnectDnsAccountInput!) { \
            connectDnsAccount(input: $i) { id label fault provider { key } } }";
        let input = json!({ "provider": "cloudflare", "token": value });
        (self.hub.post(Some(who), query, json!({ "i": input }))).await
    }

    /// The ID of a connected account.
    pub async fn account(&self) -> String {
        let made = self.connect(&self.token, TOKEN).await;
        text(&made["data"]["connectDnsAccount"]["id"])
    }

    /// As a program that says so, with the sign-in of the person.
    pub async fn ask_as_agent(&self, query: &str, variables: Value) -> Value {
        let body = json!({ "query": query, "variables": variables }).to_string();
        let declared = Request::post("/graphql")
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {}", self.token))
            .header("anima-actor", "agent")
            .body(Body::from(body))
            .unwrap();
        let (_, answer) = self.hub.send(declared).await;
        serde_json::from_str(&answer).unwrap()
    }

    /// The secret of a new API key of the person.
    pub async fn key(&self, permissions: &[&str]) -> String {
        let query = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
        let input = json!({
            "name": format!("agent-{}", permissions.len()), "scope": "WRITE", "madeFor": "USER",
            "permissions": permissions, "expiresAt": start() + TimeDelta::days(30),
        });
        let made = self.ask(query, json!({ "input": input })).await;
        text(&made["data"]["createApiKey"]["secret"])
    }

    pub async fn disconnect(&self, account: &str) -> Value {
        let query = "mutation($id: ID!) { disconnectDnsAccount(id: $id) }";
        self.ask(query, json!({ "id": account })).await
    }

    pub async fn records(&self, account: &str) -> Vec<Value> {
        let query = "query($a: ID!, $d: ID!) { dnsRecords(account: $a, domain: $d) { \
            id madeByAnima content { kind name value ttl } } }";
        let read = self.ask(query, json!({ "a": account, "d": ZONE })).await;
        (read["data"]["dnsRecords"].as_array())
            .unwrap_or_else(|| panic!("{read}"))
            .clone()
    }

    pub async fn prepare(&self, who: &str, account: &str, change: Value) -> Value {
        let mut input = change;
        input["account"] = json!(account);
        input["domain"] = json!(ZONE);
        let query = format!(
            "mutation($i: DnsChangeInput!) {{ prepareDnsChange(input: $i) {{ {CHANGE} }} }}"
        );
        (self.hub.post(Some(who), &query, json!({ "i": input }))).await
    }

    /// A proposal that the hub took.
    pub async fn prepared(&self, account: &str, change: Value) -> Value {
        let made = self.prepare(&self.token, account, change).await;
        assert!(made["errors"].is_null(), "{made}");
        made["data"]["prepareDnsChange"].clone()
    }

    /// The code of the authenticator app now.
    pub fn totp_code(&self) -> String {
        crate::totp::code(&self.secret, self.hand.now())
    }

    /// Every code that the hub can take now.
    pub fn near_codes(&self) -> [String; 3] {
        [-30, 0, 30].map(|seconds| {
            crate::totp::code(&self.secret, self.hand.now() + TimeDelta::seconds(seconds))
        })
    }

    /// By a person in a browser.
    pub async fn approve(&self, change: &Value) -> Value {
        let (query, variables) = approval(change, None);
        let (router, cookie) = &self.page;
        let from = [("cookie", &**cookie), ("origin", browser::PUBLIC)];
        (browser::post(router, &from, &query, variables).await).json()
    }

    /// With the sign-in of the command, which a program can use too.
    pub async fn approve_by_command(&self, change: &Value, totp_code: Option<&str>) -> Value {
        self.approve_with(&self.token, change, totp_code).await
    }

    pub async fn approve_with(&self, who: &str, change: &Value, code: Option<&str>) -> Value {
        let (query, variables) = approval(change, code);
        self.hub.post(Some(who), &query, variables).await
    }

    /// The state of the change after its approval.
    pub async fn approved(&self, change: &Value) -> Value {
        let done = self.approve(change).await;
        assert!(done["errors"].is_null(), "{done}");
        done["data"]["approveDnsChange"].clone()
    }

    /// The IDs of the changes that wait for an approval, and whether a person proposed each.
    pub async fn waiting(&self, who: &str) -> Vec<(String, bool)> {
        let read = (self.hub)
            .post(Some(who), "{ dnsChanges { id byPerson } }", json!({}))
            .await;
        (read["data"]["dnsChanges"].as_array())
            .unwrap_or_else(|| panic!("{read}"))
            .iter()
            .map(|one| (text(&one["id"]), one["byPerson"] == true))
            .collect()
    }

    pub async fn change(&self, change: &Value) -> Value {
        let query = format!("query($id: ID!) {{ dnsChange(id: $id) {{ {CHANGE} }} }}");
        let read = self.ask(&query, json!({ "id": change["id"] })).await;
        assert!(read["errors"].is_null(), "{read}");
        read["data"]["dnsChange"].clone()
    }
}

fn approval(change: &Value, totp_code: Option<&str>) -> (String, Value) {
    let query = format!(
        "mutation($i: ApproveDnsChangeInput!) {{ approveDnsChange(input: $i) {{ {CHANGE} }} }}"
    );
    let input = json!({ "id": change["id"], "digest": change["digest"], "totpCode": totp_code });
    (query, json!({ "i": input }))
}

pub fn text(value: &Value) -> String {
    (value.as_str())
        .unwrap_or_else(|| panic!("no text: {value}"))
        .to_owned()
}

/// A new record for an application.
pub fn paperless() -> Value {
    json!({ "action": "CREATE", "kind": "A", "name": "paperless.example.com", "value": "203.0.113.20" })
}
