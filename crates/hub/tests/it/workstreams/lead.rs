//! The tools of the lead (task WK4; WKS-013 to WKS-018, WKS-022, WKS-033, K10 Section 6.5 E). The
//! test plays the daemon of a device on its real routes: it takes a launch, reserves a thread and
//! passes on the calls of the program.

mod bounds;
mod claim;
mod proposals;
mod reading;
mod secrecy;
mod starts;
mod stops;
mod unknown;
mod waiting;

use anima_hub::{clock::Clock as _, work::workstreams::lead::runs};
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{PROJECT, REPOSITORY, Streams, input};
use crate::daemon::harness::{Daemons, PERMITTED, PVE_01, pushing_now};

const ROUTE: &str = "/work/v1/thread-tools";
const FOLDER: &str = "/var/code/example";
const READ: &str = "anima_workstream_read";
const PROPOSE: &str = "anima_workstream_piece_propose";
const MOVE: &str = "anima_workstream_piece_move";
const PROPOSE_DROP: &str = "anima_workstream_piece_propose_drop";
const ASK: &str = "anima_workstream_question_ask";
const START: &str = "anima_workstream_start_piece";
const SUMMARISE: &str = "anima_workstream_summary_write";

/// The person's side of the hub, and the daemon of `pve-01`.
struct Desk {
    streams: Streams,
    hub: Daemons,
    token: String,
    pool: PgPool,
}

/// A run of the lead of a workstream whose program is open.
struct Lead {
    workstream: Value,
    bot: Value,
    run: Uuid,
    thread: Uuid,
}

impl Desk {
    async fn new(pool: &PgPool) -> Self {
        let mut streams = Streams::new(pool).await;
        let hub = Daemons::served(pool, pushing_now(pool).await).await;
        // The second hub set the account anew, which ended the first sign-in.
        streams.bots.token = streams.bots.hub.token().await;
        let token = hub.token_for(PVE_01).await;
        let desk = Self {
            streams,
            hub,
            token,
            pool: pool.clone(),
        };
        assert_eq!(desk.claim().await.0, StatusCode::NO_CONTENT);
        desk
    }

    /// The status, the headers that say how to keep it, and the text of an answer to `token`.
    async fn send(&self, token: &str, route: &str, body: &Value) -> (StatusCode, String, String) {
        let request = Request::post(route)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = self.hub.answer(request, PERMITTED).await;
        let status = response.status();
        let kept = response.headers().get(header::CACHE_CONTROL);
        let kept = kept.map_or("", |value| value.to_str().unwrap()).to_owned();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, kept, String::from_utf8(bytes.to_vec()).unwrap())
    }

    async fn post(&self, route: &str, body: Value) -> (StatusCode, Value) {
        let (status, _, text) = self.send(&self.token, route, &body).await;
        (status, serde_json::from_str(&text).unwrap_or(Value::Null))
    }

    /// What the daemon of the device says when it asks for work.
    fn offer() -> Value {
        json!({
            "device": PVE_01, "switch": "on", "threads": "on",
            "types": ["agent_thread"], "kinds": ["person"], "os": "linux",
            "architecture": "x86_64",
            "free": {"slots": 1, "memoryBytes": 0, "diskBytes": 0},
            "threadTargets": [{"project": PROJECT, "folder": FOLDER, "program": "codex"}]
        })
    }

    async fn claim(&self) -> (StatusCode, Value) {
        self.post("/work/v1/claim", Self::offer()).await
    }

    /// A new launch that waits for the device.
    async fn launch(&self) -> Uuid {
        let launch = Uuid::now_v7();
        let start = "mutation($input: AgentThreadStartInput!) { \
            startAgentThread(input: $input) { state } }";
        let started = json!({"input": { "launch": launch, "device": PVE_01, "project": PROJECT,
            "folder": FOLDER, "program": "codex", "access": "ask", "prompt": "Lead the work." }});
        let started = self.hub.operate(start, started).await;
        let state = &started["data"]["startAgentThread"]["state"];
        assert_eq!(state, "queued", "{started}");
        launch
    }

    /// The device takes the launch `launch` and reserves a thread for it.
    async fn dispatched(&self, launch: Uuid) -> Uuid {
        let (status, work) = self.claim().await;
        assert_eq!(status, StatusCode::OK, "{work}");
        let thread = Uuid::now_v7();
        let asked = json!({"device": PVE_01, "launch": launch, "work": work["id"], "attempt": 1,
            "runner": thread});
        let (status, granted) = self.post("/work/v1/thread-dispatch", asked).await;
        assert_eq!(status, StatusCode::OK, "{granted}");
        thread
    }

    /// A bot of Codex with this name.
    async fn bot(&self, name: &str) -> Value {
        self.streams.bots.make(name, "Lead the work.").await["id"].clone()
    }

    /// The open record of `run` of `bot`, as the start of a run on a node writes it.
    async fn opened(&self, run: Uuid, bot: &Value) {
        sqlx::query(
            "INSERT INTO bots.runs (run, bot_id, device_id, started_at) \
             VALUES ($1, $2::uuid, $3::uuid, $4)",
        )
        .bind(run)
        .bind(bot.as_str())
        .bind(PVE_01)
        .bind(self.hub.clock.now())
        .execute(&self.pool)
        .await
        .unwrap();
    }

    async fn recorded(&self, run: Uuid, workstream: &Value) {
        let of = workstream.as_str().unwrap().parse().unwrap();
        let mut conn = self.pool.acquire().await.unwrap();
        runs::record(&mut conn, run, of, self.hub.clock.now())
            .await
            .unwrap();
    }

    /// The run of the lead `name` of a new workstream at `level`.
    async fn leading(&self, name: &str, mut wanted: Value) -> Lead {
        let bot = self.bot(name).await;
        wanted["leadBotId"] = bot.clone();
        let workstream = self.streams.made(wanted).await["id"].clone();
        let run = self.launch().await;
        self.opened(run, &bot).await;
        self.recorded(run, &workstream).await;
        let thread = self.dispatched(run).await;
        Lead {
            workstream,
            bot,
            run,
            thread,
        }
    }

    async fn lead(&self) -> Lead {
        self.leading("lead", input("Billing")).await
    }

    /// The whole answer to `ask` (the member `list` or `call`) of the thread `thread`.
    async fn asked(&self, thread: Uuid, ask: Value) -> (StatusCode, Value) {
        let mut body = ask;
        body["device"] = json!(PVE_01);
        body["thread"] = json!(thread);
        self.post(ROUTE, body).await
    }

    async fn calls(&self, lead: &Lead, name: &str, arguments: Value) -> (StatusCode, Value) {
        let call = json!({"call": { "name": name, "arguments": arguments }});
        self.asked(lead.thread, call).await
    }

    /// The text of a call that the hub does.
    async fn done(&self, lead: &Lead, name: &str, arguments: Value) -> String {
        let (status, said) = self.calls(lead, name, arguments).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        assert_eq!(said["refused"], false, "{said}");
        said["content"].as_str().unwrap().to_owned()
    }

    /// The words of a call that the hub refuses.
    async fn refused(&self, lead: &Lead, name: &str, arguments: Value) -> String {
        let (status, said) = self.calls(lead, name, arguments).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        assert_eq!(said["refused"], true, "{said}");
        said["content"].as_str().unwrap().to_owned()
    }

    async fn read(&self, lead: &Lead) -> Value {
        let text = self.done(lead, READ, json!({})).await;
        serde_json::from_str(&text).unwrap()
    }

    async fn get(&self, lead: &Lead) -> Value {
        self.streams.get(&lead.workstream).await
    }
}

/// A piece that a lead proposes with `key`.
fn proposal(key: &str) -> Value {
    json!({ "key": key, "title": "Move the numbers", "serves": "The purpose names the invoices." })
}

fn question(key: &str) -> Value {
    json!({ "key": key, "question": "Which numbers?", "options": ["Keep them", "New ones"] })
}
