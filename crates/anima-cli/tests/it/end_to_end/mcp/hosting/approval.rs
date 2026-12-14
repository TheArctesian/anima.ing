//! A separate cookie session and one fresh TOTP step for each approved install.
use anima_hub::{
    clock::Clock,
    fleet::{
        access::{NewOperator, Password, create_operator},
        credentials::Vault,
    },
};
use chrono::{DateTime, TimeDelta, TimeZone as _, Utc};
use hmac::{Hmac, KeyInit as _, Mac as _};
use serde_json::{Value, json};
use sha1::Sha1;
use sqlx::PgPool;
use std::sync::atomic::{AtomicI64, Ordering};
use zeroize::Zeroizing;

use crate::kit::real_hub::{PASSWORD, RealHub, USERNAME, vault_key};

pub(super) struct Steps(AtomicI64);

impl Clock for Steps {
    fn now(&self) -> DateTime<Utc> {
        DateTime::from_timestamp(self.0.load(Ordering::SeqCst), 0).unwrap()
    }
}

impl Steps {
    pub(super) fn new() -> Self {
        // Match the Hub integration suite’s fixed starting instant.
        let start = Utc.with_ymd_and_hms(2030, 5, 5, 12, 0, 0).unwrap();
        Self(AtomicI64::new(start.timestamp()))
    }

    // RFC 6238's public SHA-1 fixture. The clock advances in the test without sleeping.
    pub(super) fn next(&self) -> String {
        self.0.fetch_add(30, Ordering::SeqCst);
        let counter = u64::try_from(self.now().timestamp() / 30).unwrap();
        let mut mac = Hmac::<Sha1>::new_from_slice(b"12345678901234567890").unwrap();
        mac.update(&counter.to_be_bytes());
        let hash = mac.finalize().into_bytes();
        let offset = usize::from(hash[19] & 15);
        let word = u32::from_be_bytes(hash[offset..offset + 4].try_into().unwrap());
        format!("{:06}", (word & 0x7fff_ffff) % 1_000_000)
    }

    fn credentials(&self) -> Value {
        json!({"input":{"username":USERNAME,"password":PASSWORD,"totpCode":self.next()}})
    }

    pub(super) async fn login(&self, pool: &PgPool, hub: &RealHub) -> String {
        let vault = Vault::from_key_file(vault_key().path()).unwrap();
        let new = NewOperator {
            username: USERNAME.to_owned(),
            password: Password::new(PASSWORD.to_owned()),
            secret: Zeroizing::new("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".to_owned()),
            code: Zeroizing::new(self.next()),
        };
        create_operator(pool, &vault, new, self.now())
            .await
            .unwrap();
        let query = "mutation($input: LoginInput!) { login(input: $input) { token } }";
        let response = hub.graphql(None, query, self.credentials()).await;
        response["data"]["login"]["token"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    pub(super) async fn key(
        &self,
        hub: &RealHub,
        login: &str,
        (name, permission): (&str, &str),
    ) -> (Value, String) {
        let query =
            "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { key { id } secret } }";
        let input = json!({"input":{"name":name,"scope":"WRITE","madeFor":"AGENT",
            "permissions":[permission],"expiresAt":self.now()+TimeDelta::days(2)}});
        let response = hub.data(login, query, input).await;
        let key = &response["createApiKey"];
        (
            key["key"]["id"].clone(),
            key["secret"].as_str().unwrap().to_owned(),
        )
    }

    pub(super) async fn browser(&self, hub: &RealHub) -> reqwest::RequestBuilder {
        let request = reqwest::Client::builder()
            .no_proxy()
            .build()
            .unwrap()
            .post(format!("{}/graphql", hub.origin))
            .header("origin", &hub.origin)
            .header("content-type", "application/json");
        let query = "mutation($input: LoginInput!) { signInBrowser(input: $input) { expiresAt } }";
        let response = request
            .try_clone()
            .unwrap()
            .body(json!({"query":query,"variables":self.credentials()}).to_string())
            .send()
            .await
            .unwrap();
        let cookie = response.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap();
        request.header("cookie", cookie)
    }

    pub(super) async fn approve(&self, browser: &reqwest::RequestBuilder, row: &Value) -> Value {
        let query = "mutation($input: HostingApprovalInput!) {
          approveHostingRequest(input: $input) { id deviceId jobId applicationId jobState }
        }";
        let input = json!({"id":row["id"],"revision":row["revision"],
            "recipeRevision":row["recipeRevision"],"totpCode":self.next()});
        let response = browser_data(browser, query, json!({"input":input})).await;
        let receipt = &response["approveHostingRequest"];
        assert_eq!(receipt["id"], row["id"]);
        assert_eq!(receipt["deviceId"], row["deviceId"]);
        assert_eq!(receipt["jobState"], "QUEUED");
        receipt.clone()
    }
}

pub(super) async fn browser_data(
    browser: &reqwest::RequestBuilder,
    query: &str,
    variables: Value,
) -> Value {
    let body = json!({"query":query,"variables":variables}).to_string();
    let answer = browser
        .try_clone()
        .unwrap()
        .body(body)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let response: Value = serde_json::from_str(&answer).unwrap();
    assert!(response.get("errors").is_none(), "{response}");
    response["data"].clone()
}
