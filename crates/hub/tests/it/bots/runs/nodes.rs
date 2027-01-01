//! The end of a run on a node (THR-264, THR-265, THR-270; `DEF-027`). The test plays the
//! daemon of `pve-01` on its real routes: it takes the launch of the bot, binds a thread and
//! uploads the entries that `thread_sync` uploads. The hub must see the end of the run by itself.

mod accounts;
mod children;
mod ends;
mod gaps;
mod leads;
mod pauses;
mod results;

pub(super) use self::leads::NoLeads;

use anima_hub::clock::Clock as _;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{READY, Scene, at, confirm, hourly, ticking};
use crate::bots::{DEVICE, PROJECT};
use crate::daemon::{
    batches::time,
    harness::{Daemons, PERMITTED, pushing_now},
};

const FOLDER: &str = "/var/code/example";
const RUNNER: &str = "00000000-0000-4000-8000-000000000020";
const NEXT_RUNNER: &str = "00000000-0000-4000-8000-000000000021";
const DONE: &str = "Fixed in `src/lib.rs`.";
const END: &str =
    "mutation($input: AgentThreadStopInput!) { stopAgentThread(input: $input) { state } }";

/// The daemon of `pve-01`, as the hub sees it.
struct Node {
    hub: Daemons,
    token: String,
}

/// A thread that the daemon bound to a launch, and how much of it the hub has.
struct Thread {
    launch: String,
    runner: &'static str,
    id: String,
    sent: usize,
    revision: usize,
    /// The tools that the claimed item named, and the first prompt.
    tools: Value,
    prompt: Value,
}

impl Node {
    /// The node on `hub`, whose operator signs in again: the hub of the scene set the account anew.
    async fn on(mut hub: Daemons) -> Self {
        hub.operator = hub.sign_in().await;
        let token = hub.token_for(DEVICE).await;
        let node = Self { hub, token };
        assert_eq!(node.claim().await.0, StatusCode::NO_CONTENT);
        node
    }

    async fn post(&self, route: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::post(route)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {}", self.token))
            .body(Body::from(body.to_string()))
            .unwrap();
        let (status, body) = self.hub.send(request, PERMITTED).await;
        (status, serde_json::from_str(&body).unwrap_or(Value::Null))
    }

    /// The daemon offers its folder and takes the launch that waits, if one does.
    async fn claim(&self) -> (StatusCode, Value) {
        let offer = json!({
            "device": DEVICE, "switch": "on", "threads": "on",
            "types": ["agent_thread"], "kinds": ["person"], "os": "linux",
            "architecture": "x86_64",
            "free": {"slots": 1, "memoryBytes": 0, "diskBytes": 0},
            "threadTargets": [{"project": PROJECT, "folder": FOLDER, "program": "codex"}]
        });
        self.post("/work/v1/claim", offer).await
    }

    /// The daemon takes the launch `launch`, starts the thread `runner` for it and says so.
    async fn takes(&self, launch: &str, runner: &'static str) -> Thread {
        let (status, work) = self.claim().await;
        assert_eq!(status, StatusCode::OK, "{work}");
        let asked = json!({"device": DEVICE, "launch": launch, "work": work["id"], "attempt": 1,
            "runner": runner});
        let (status, granted) = self.post("/work/v1/thread-dispatch", asked).await;
        assert_eq!(status, StatusCode::OK, "{granted}");
        let mut thread = Thread {
            launch: launch.to_owned(),
            runner,
            id: String::new(),
            sent: 0,
            revision: 0,
            tools: work["parameters"]["tools"].clone(),
            prompt: Value::Null,
        };
        self.says(
            &mut thread,
            "idle",
            &[json!({"change": "state", "state": "idle"})],
        )
        .await;
        let created = json!({"device": DEVICE, "launch": launch, "work": work["id"], "attempt": 1,
            "outcome": "created", "thread": runner, "cause": null});
        let (status, bound) = self.post("/work/v1/thread-launch-evidence", created).await;
        assert_eq!(status, StatusCode::OK, "{bound}");
        assert_eq!(bound["thread"], json!(thread.id));
        let control = json!({"device": DEVICE, "launch": launch, "runner": runner,
            "offer": {"process": "process-1", "revision": 1, "actions": ["prompt", "stop"],
                "stopTargets": [{"kind": "end", "process": "process-1"}], "requests": []}});
        let (status, offered) = self.post("/work/v1/thread-control", control).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{offered}");
        thread.prompt = self.obeys("prompt").await;
        thread
    }

    /// The daemon takes the one command that waits, of the kind `kind`, and records it; its payload.
    async fn obeys(&self, kind: &str) -> Value {
        let (status, waiting) = self
            .post("/work/v1/commands", json!({"device": DEVICE}))
            .await;
        assert_eq!(status, StatusCode::OK, "{waiting}");
        let commands = waiting["commands"].as_array().expect("commands");
        assert_eq!(commands.len(), 1, "{waiting}");
        assert_eq!(commands[0]["payload"]["kind"], kind, "{waiting}");
        let done = json!({"id": commands[0]["id"], "outcome": "recorded", "cause": null});
        let (status, kept) = self.post("/work/v1/command-result", done).await;
        assert_eq!(status, StatusCode::OK, "{kept}");
        commands[0]["payload"].clone()
    }

    /// The person ends `thread`, and the daemon does it.
    async fn ended_by_the_person(&self, thread: &Thread) {
        let input = json!({"command": "end-1", "thread": thread.id,
            "target": {"kind": "end", "process": "process-1"}});
        let ended = self.hub.operate(END, json!({ "input": input })).await;
        assert!(ended["errors"].is_null(), "{ended}");
        self.obeys("stop").await;
    }

    /// The daemon uploads `contents`, the next entries of `thread`, whose state is now `state`.
    async fn says(&self, thread: &mut Thread, state: &str, contents: &[Value]) {
        thread.revision += 1;
        let entries: Vec<Value> = (thread.sent + 1..)
            .zip(contents)
            .map(|(sequence, content)| json!({"sequence": sequence, "content": content}))
            .collect();
        let now = time(self.hub.clock.now());
        let summary = json!({"runnerId": thread.runner, "program": "codex", "state": state,
            "title": "hourly", "startedAt": now, "activityAt": now, "revision": thread.revision});
        let body = json!({"device": DEVICE, "summary": summary, "entries": entries});
        let (status, kept) = self.post("/daemon/v1/threads/entries", body).await;
        assert_eq!(status, StatusCode::OK, "{kept}");
        thread.sent += contents.len();
        kept["id"]
            .as_str()
            .expect("a thread")
            .clone_into(&mut thread.id);
    }
}

fn prompt() -> Value {
    json!({"change": "prompt", "text": "Do the work.", "source": "remote"})
}

fn state(state: &str) -> Value {
    json!({"change": "state", "state": state})
}

fn turn_started() -> Value {
    json!({"change": "said", "event": {"kind": "turn_started", "turn": "turn-1"}})
}

fn turn_ended(outcome: &str) -> Value {
    json!({"change": "said", "event": {"kind": "turn_ended", "outcome": outcome, "detail": null,
        "refused": 0}})
}

fn message(text: &str) -> Value {
    super::replies::message(text)
}

/// A bot of Codex on the node, confirmed, with one time of its schedule that waits and an older
/// mention on issue 3, which starts first.
async fn mentioned(scene: &Scene, pool: &PgPool) -> String {
    let place = json!({"deviceId": DEVICE, "folder": FOLDER});
    let bot = hourly(&scene.bots, "hourly", Some(place)).await;
    confirm(&scene.bots, &bot).await;
    tick(scene, pool, 200).await;
    super::replies::mention(pool, &bot, "issue#3").await;
    bot
}

async fn tick(scene: &Scene, pool: &PgPool, minutes: i64) {
    ticking(pool, &scene.bots, READY)
        .round(at(minutes))
        .await
        .expect("a tick");
}

/// The run of the mention of a new bot, taken by the node before its first turn.
async fn taken(scene: &Scene, node: &Node, pool: &PgPool) -> (String, Thread) {
    let bot = mentioned(scene, pool).await;
    assert_eq!(scene.round(201).await.started, 1, "the mention");
    let launch = scene.active_run(&bot).await;
    let thread = node.takes(launch.as_str().expect("a run"), RUNNER).await;
    assert_eq!(scene.round(202).await.ended, 0, "no turn ran yet");
    (bot, thread)
}

/// The run of the mention, taken by the node and at work on its first turn.
async fn working(pool: &PgPool) -> (Scene, Node, String, Thread) {
    let hub = Daemons::at(pool, pushing_now(pool).await).await;
    let scene = Scene::new(pool).await;
    let node = Node::on(hub).await;
    let (bot, mut thread) = taken(&scene, &node, pool).await;
    let begun = [prompt(), turn_started(), state("working")];
    node.says(&mut thread, "working", &begun).await;
    assert_eq!(scene.round(203).await.ended, 0, "the turn runs");
    assert_eq!(scene.active_run(&bot).await, json!(thread.launch));
    (scene, node, bot, thread)
}
