use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use anima_hub::{clock::Clock, fleet::cloud_servers::CloudServers, schema::Dependencies};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::cloud::{FakeCloud, TOKEN};
use crate::{
    hub::{Hub, start},
    link::control::{FakeLink, INVITE, KEY, linked, ok, signed_in_hub},
    totp::enrol,
};

const CONNECT: &str = "mutation($i: ConnectCloudAccountInput!) { \
    connectCloudAccount(input: $i) { id label state provider { key } } }";
const CREATE: &str = "mutation($i: CreateCloudServerInput!) { \
    createCloudServer(input: $i) { id name state } }";
const DELETE: &str = "mutation($id: ID!, $c: String!) { deleteCloudServer(id: $id, confirm: $c) }";
const SERVERS: &str = "{ cloudServers { id name state fault type location device { id name } account { state fault } } }";

/// A clock that a test moves.
struct Hand(Mutex<DateTime<Utc>>);

impl Clock for Hand {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// A hub with a link and one cloud.
pub struct Yard {
    pub hub: Hub,
    pub token: String,
    pub cloud: Arc<FakeCloud>,
    pub link: FakeLink,
    on_link: Arc<AtomicBool>,
    rounds: CloudServers,
    hand: Arc<Hand>,
}

impl Yard {
    pub async fn new(pool: &PgPool) -> Self {
        let on_link = Arc::new(AtomicBool::new(false));
        let link = one_computer(on_link.clone());
        let cloud = Arc::new(FakeCloud::default());
        let hand = Arc::new(Hand(Mutex::new(start())));
        let secret = enrol(pool).await;
        let parts = Dependencies {
            cloud_caller: cloud.clone(),
            ..linked(pool, &link, hand.clone())
        };
        let rounds = parts.cloud_servers();
        let (hub, token) = signed_in_hub(pool, parts, &secret).await;
        Self {
            hub,
            token,
            cloud,
            link,
            on_link,
            rounds,
            hand,
        }
    }

    pub async fn round(&self) {
        self.rounds.follow_all().await.unwrap();
    }

    pub fn later(&self, minutes: i64) {
        *self.hand.0.lock().unwrap() += TimeDelta::minutes(minutes);
    }

    /// The new server runs the install: it joins the link with the name `web-1`.
    pub fn joins_link(&self) {
        self.on_link.store(true, Ordering::SeqCst);
    }

    pub async fn connect(&self, token: &str, value: &str) -> Value {
        let input = json!({
            "provider": "hetzner", "credentials": [{ "key": "token", "value": value }],
        });
        self.hub
            .post(Some(token), CONNECT, json!({ "i": input }))
            .await
    }

    /// The ID of a connected account.
    pub async fn account(&self) -> String {
        let made = self.connect(&self.token, TOKEN).await;
        text(&made["data"]["connectCloudAccount"]["id"])
    }

    pub async fn create(&self, token: &str, account: &str, name: &str) -> Value {
        let input = json!({
            "account": account, "name": name, "location": "fsn1", "type": "cx23",
            "image": "ubuntu-24.04",
        });
        self.hub
            .post(Some(token), CREATE, json!({ "i": input }))
            .await
    }

    /// The ID of a server that is ordered.
    pub async fn ordered(&self) -> String {
        let account = self.account().await;
        let made = self.create(&self.token, &account, "web-1").await;
        text(&made["data"]["createCloudServer"]["id"])
    }

    pub async fn delete(&self, token: &str, id: &str, confirm: &str) -> Value {
        let variables = json!({ "id": id, "c": confirm });
        self.hub.post(Some(token), DELETE, variables).await
    }

    pub async fn servers(&self) -> Vec<Value> {
        let listed = self.hub.post(Some(&self.token), SERVERS, json!({})).await;
        let servers = listed["data"]["cloudServers"].as_array();
        servers.unwrap_or_else(|| panic!("{listed}")).clone()
    }
}

pub fn text(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or_else(|| panic!("no text: {value}"))
        .to_owned()
}

fn one_computer(on_link: Arc<AtomicBool>) -> FakeLink {
    FakeLink::start(move |request| match request["verb"].as_str() {
        Some("invites.make") => ok(&json!({ "invite": INVITE, "expires": "2030-05-06T12:00:00Z" })),
        Some("devices.revoke") => {
            on_link.store(false, Ordering::SeqCst);
            ok(&json!({ "streamsClosed": 1 }))
        }
        Some("devices.list") if on_link.load(Ordering::SeqCst) => ok(&json!([{
            "key": KEY, "fingerprint": "1a2b3c4d", "name": "web-1",
            "address": "fd41:4e49:4d41::7", "expires": "2030-08-03T12:00:00Z",
            "streams": 1, "path": "direct",
        }])),
        _ => ok(&json!([])),
    })
}
