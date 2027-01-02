//! A hub with one connected provider, which [`Script`] plays, and the credential of a real model
//! address.

use std::{
    collections::VecDeque,
    net::Ipv4Addr,
    sync::{Arc, Mutex},
    time::Duration,
};

use anima_hub::fleet::{
    cloud_servers::providers::{Call, Unreachable},
    events::{Bus, ClientAddr, Operator, Trail},
    model_gateway::{
        connection::{self, Connecting},
        provider::{Opened, Provider},
        routes,
        upstream::Upstream,
    },
};
use async_trait::async_trait;
use axum::{
    Router,
    body::{Body, Bytes},
    http::Request,
    response::Response,
};
use futures_util::{StreamExt as _, stream};
use http_body_util::BodyExt as _;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt as _;

use crate::{
    compute::model_address::issued,
    daemon::harness::Daemons,
    hub::{start, test_vault},
};

pub const KEY: &str = "sk-only-for-this-test";

/// What the provider got, with no wiped types.
pub struct Got {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Value,
}

#[derive(Default)]
pub struct Script {
    pub answers: Mutex<VecDeque<Opened>>,
    pub got: Mutex<Vec<Got>>,
}

#[async_trait]
impl Provider for Script {
    async fn open(&self, call: Call) -> Result<Opened, Unreachable> {
        assert!(!call.own_address, "only a public address may be reached");
        let headers = call.headers.iter();
        self.got.lock().unwrap().push(Got {
            url: call.url,
            headers: headers
                .map(|(name, value)| ((*name).to_owned(), value.as_str().to_owned()))
                .collect(),
            body: serde_json::from_slice(&call.body.unwrap()).unwrap(),
        });
        self.answers.lock().unwrap().pop_front().ok_or(Unreachable)
    }
}

pub fn opened(status: u16, media: &str, body: &str) -> Opened {
    Opened {
        status,
        content_type: Some(media.to_owned()),
        retry_after: None,
        parts: stream::iter([Ok(Bytes::from(body.to_owned()))]).boxed(),
    }
}

pub struct Yard {
    pub hub: Daemons,
    pub gateway: Router,
    pub script: Arc<Script>,
    pub credential: String,
    pub pool: PgPool,
}

impl Yard {
    pub async fn new(pool: &PgPool, upstream: Upstream) -> Self {
        let hub = Daemons::served(pool, start()).await;
        let credential = issued(&hub).await;
        let script = Arc::new(Script::default());
        let gateway = routes::router(
            (pool.clone(), hub.clock.clone()),
            test_vault(),
            script.clone(),
        );
        connect(pool, upstream).await;
        Self {
            hub,
            gateway,
            script,
            credential,
            pool: pool.clone(),
        }
    }

    pub fn answers(&self, opened: Opened) {
        self.script.answers.lock().unwrap().push_back(opened);
    }

    pub async fn ask(&self, path: &str, credential: &str, body: impl Into<Body>) -> Response {
        let request = Request::post(path)
            .header("authorization", format!("Bearer {credential}"))
            .header("content-type", "application/json")
            .header("cookie", "a=b")
            .header("x-api-key", "the-key-of-the-program")
            .body(body.into())
            .unwrap();
        self.gateway.clone().oneshot(request).await.unwrap()
    }

    pub async fn asked(&self, path: &str, body: &str) -> (u16, String) {
        let response = self.ask(path, &self.credential, body.to_owned()).await;
        let status = response.status().as_u16();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    /// The one record, which is written after the request ended.
    pub async fn record(&self) -> Value {
        for _ in 0..200 {
            let row: Option<Value> = sqlx::query_scalar(
                "SELECT to_jsonb(u) FROM compute.model_address_uses u ORDER BY id DESC LIMIT 1",
            )
            .fetch_optional(&self.pool)
            .await
            .unwrap();
            if let Some(row) = row {
                return row;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("no record of use");
    }
}

/// Connects the provider `deep`, which offers the one model `org/Big`.
pub async fn connect(pool: &PgPool, upstream: Upstream) {
    let vault = test_vault();
    let asked = Connecting {
        name: "deep",
        upstream,
        key: KEY,
        agreed: true,
    };
    let mut tx = pool.begin().await.unwrap();
    let bus = Bus::new(1);
    let client = ClientAddr(Ipv4Addr::LOCALHOST.into());
    let trail = Trail::new(&bus, (Operator::hub(), client), start());
    let made = connection::connect(&mut tx, &vault, asked, (trail, start())).await;
    made.expect("a connected provider");
    sqlx::query("UPDATE model_gateway.upstreams SET models = '{org/Big}'")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

pub fn compatible() -> Upstream {
    Upstream::openai_compatible("https://api.example.com/v1").unwrap()
}
