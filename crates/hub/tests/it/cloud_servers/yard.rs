use std::{
    io::Read as _,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use anima_hub::{
    clock::Clock,
    fleet::cloud_servers::CloudServers,
    schema::{CloudServerEnds, Dependencies},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::cloud::{FakeCloud, TOKEN};
use crate::{
    hub::{Hub, start},
    link::control::{FakeLink, INVITE, KEY, linked, ok, refusal, signed_in_hub},
    totp::enrol,
};

const CONNECT: &str = "mutation($i: ConnectCloudAccountInput!) { \
    connectCloudAccount(input: $i) { id label state provider { key } } }";
const CREATE: &str = "mutation($i: CreateCloudServerInput!) { \
    createCloudServer(input: $i) { id name state } }";
const DELETE: &str = "mutation($id: ID!, $c: String!) { deleteCloudServer(id: $id, confirm: $c) }";
const SERVERS: &str = "{ cloudServers { id name state fault type location monthly deleteAt idleMinutes endFault imported providerName device { id name } account { state fault } } }";

const CLAIM: &str = "mutation($c: String!) { \
    claimComputerEnrolment(claim: $c, os: LINUX) { code } }";

/// The install code that the server finds at its first boot.
pub fn install_code(order: &Value) -> String {
    let form = order["user_data"].as_str().unwrap();
    let file = form.split("- path: ").nth(2).unwrap();
    assert!(file.starts_with("/root/anima-install-code"), "{file}");
    let content = file.split("content: ").nth(1).unwrap().lines().next();
    let packed = STANDARD.decode(content.unwrap()).unwrap();
    let mut code = String::new();
    flate2::read::GzDecoder::new(&packed[..])
        .read_to_string(&mut code)
        .unwrap();
    code.trim().to_owned()
}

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
    /// The link refuses to take a computer off.
    pub keeps: Arc<AtomicBool>,
    rounds: CloudServers,
    ends: CloudServerEnds,
    hand: Arc<Hand>,
}

impl Yard {
    pub async fn new(pool: &PgPool) -> Self {
        let on_link = Arc::new(AtomicBool::new(false));
        let keeps = Arc::new(AtomicBool::new(false));
        let link = one_computer(on_link.clone(), keeps.clone());
        let cloud = Arc::new(FakeCloud::default());
        let hand = Arc::new(Hand(Mutex::new(start())));
        let secret = enrol(pool).await;
        let parts = Dependencies {
            cloud_caller: cloud.clone(),
            ..linked(pool, &link, hand.clone())
        };
        let rounds = parts.cloud_servers();
        let ends = CloudServerEnds::new(&parts);
        let (hub, token) = signed_in_hub(pool, parts, &secret).await;
        Self {
            hub,
            token,
            cloud,
            link,
            on_link,
            keeps,
            rounds,
            ends,
            hand,
        }
    }

    pub async fn round(&self) {
        self.rounds.follow_all().await.unwrap();
    }

    /// The hub deletes the servers whose end came.
    pub async fn ends(&self) {
        self.ends.round().await.unwrap();
    }

    pub fn now(&self) -> DateTime<Utc> {
        self.hand.now()
    }

    pub fn later(&self, minutes: i64) {
        *self.hand.0.lock().unwrap() += TimeDelta::minutes(minutes);
    }

    /// The new server runs the install: it joins the link with the name `web-1`.
    pub fn joins_link(&self) {
        self.on_link.store(true, Ordering::SeqCst);
    }

    /// The link does not list the server.
    pub fn leaves_link(&self) {
        self.on_link.store(false, Ordering::SeqCst);
    }

    /// The new server installs Anima and enrols with `claim`, and the hub looks at its servers.
    pub async fn joins(&self, claim: &str) {
        self.enrols(claim).await;
        self.round().await;
    }

    pub async fn enrols(&self, claim: &str) {
        self.joins_link();
        let computer = self.hub.from("[fd41:4e49:4d41::7]");
        let enrolled = computer.post(None, CLAIM, json!({ "c": claim })).await;
        assert!(enrolled["errors"].is_null(), "{enrolled}");
    }

    /// A server that is a device, with `end`.
    pub async fn joined(&self, end: Value) -> Value {
        let account = self.account().await;
        let made = self.order(&self.token, &account, end).await;
        assert!(made["errors"].is_null(), "{made}");
        self.cloud.runs();
        self.round().await;
        let order = self.cloud.state().orders[0].clone();
        let code = install_code(&order);
        self.joins(code.split('.').nth(2).unwrap()).await;
        let server = self.servers().await[0].clone();
        assert_eq!(server["state"], "JOINED", "{server}");
        server
    }

    pub async fn connect(&self, token: &str, value: &str) -> Value {
        let input = json!({
            "provider": "hetzner", "credentials": [{ "key": "token", "value": value }],
        });
        self.hub
            .post(Some(token), CONNECT, json!({ "i": input }))
            .await
    }

    /// Connects with the text that the provider showed.
    pub async fn paste(&self, text: &str) -> Value {
        let input = json!({ "provider": "hetzner", "credentials": [], "pasted": text });
        self.hub
            .post(Some(&self.token), CONNECT, json!({ "i": input }))
            .await
    }

    /// The ID of a connected account.
    pub async fn account(&self) -> String {
        let made = self.connect(&self.token, TOKEN).await;
        text(&made["data"]["connectCloudAccount"]["id"])
    }

    pub async fn create(&self, token: &str, account: &str, name: &str) -> Value {
        self.send(token, account, (name, Value::Null)).await
    }

    /// Orders `web-1` with an end.
    pub async fn order(&self, token: &str, account: &str, end: Value) -> Value {
        self.send(token, account, ("web-1", end)).await
    }

    async fn send(&self, token: &str, account: &str, (name, end): (&str, Value)) -> Value {
        let input = json!({
            "account": account, "name": name, "location": "fsn1", "type": "cx23",
            "image": "ubuntu-24.04", "end": end,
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

fn one_computer(on_link: Arc<AtomicBool>, keeps: Arc<AtomicBool>) -> FakeLink {
    FakeLink::start(move |request| match request["verb"].as_str() {
        Some("invites.make") => ok(&json!({ "invite": INVITE, "expires": "2030-05-06T12:00:00Z" })),
        Some("devices.revoke") if keeps.load(Ordering::SeqCst) => refusal("INTERNAL"),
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
