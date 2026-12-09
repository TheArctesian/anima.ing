//! Task TH193 with a throwaway PostgreSQL and a runner played by the test on the real socket of
//! the hub (K12): a waiting time of the schedule becomes a run on the hub runner and ends; a start
//! that the runner refuses waits again; `stopBot` stops the run; no token, sign-in or instruction
//! reaches the audit log (THR-264, THR-265, THR-280; K12 Sections 5.4, 7.3 and 7.5; OD-THR158 A).

use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::bots::{
        runner::channel::{
            Link, RunnerState, Timing,
            listen::{self, Listening},
        },
        runs::{Forge, Round, Running, Starter},
    },
};
use anima_runner_channel::{
    admission::Need,
    frame, handshake,
    message::{FromHub, RunKind, StopReason, decode_from_hub},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tempfile::TempDir;
use tokio::net::UnixStream;

use super::{
    Bots,
    github::{GIT_TOKEN, Github},
    runner::{Silent, bots_with, token, version},
    schedule::{Facts, INSTRUCTIONS, READY, at, confirm, hourly, ticking, triggers},
};
use crate::hub::{start, test_vault};

const SIGN_IN: &str = "harness";
const STATE: &str = "query($id: ID!) { bot(id: $id) { activeRun } }";
const THREAD: &str = "query($id: ID!) { agentThread(id: $id) { summary { onHub deviceId } entries { content } lastSequence } }";
const STOP: &str = "mutation($id: ID!) { stopBot(id: $id) { activeRun } }";

/// The hub, its runner on a socket that the test speaks for, and GitHub.
struct Scene {
    bots: Bots,
    link: Link,
    runner: UnixStream,
    github: Arc<Github>,
    starter: Starter,
    _folder: TempDir,
}

impl Scene {
    async fn new(pool: &PgPool) -> Self {
        let link = Link::new(Need::PLACEHOLDER);
        let bots = bots_with(pool, link.clone()).await;
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("runner.sock");
        let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
        let listening = Listening {
            link: link.clone(),
            token: token(),
            runner_uid: rustix::process::getuid().as_raw(),
            hub_version: version(),
            timing: Timing::K12,
            clock: Arc::clone(&clock),
            refusals: Arc::new(Silent),
        };
        tokio::spawn(listen::serve(
            listen::bind(&path).expect("bound"),
            Arc::new(listening),
        ));
        let mut runner = UnixStream::connect(&path).await.expect("connected");
        handshake::prove(&mut runner, &token(), &version())
            .await
            .expect("proved");
        let github = Arc::new(Github::default());
        let running = Running {
            pool: pool.clone(),
            bus: bots.hub.bus.clone(),
            link: link.clone(),
            vault: test_vault(),
            forge: Arc::clone(&github) as Arc<dyn Forge>,
            nodes: Arc::new(Facts(READY)),
            clock,
            random: || Some([9; 16]),
        };
        let starter = Starter::new(running);
        let mut scene = Self {
            bots,
            link,
            runner,
            github,
            starter,
            _folder: folder,
        };
        scene.send(&ready(&[])).await;
        for _ in 0..100 {
            if scene.link.view().state == RunnerState::Ready {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(scene.link.view().state, RunnerState::Ready);
        scene
    }

    async fn send(&mut self, value: &Value) {
        let bytes = serde_json::to_vec(value).expect("json");
        frame::write(&mut self.runner, &bytes).await.expect("sent");
    }

    /// The next frame from the hub that is not a ping.
    async fn receive(&mut self) -> FromHub {
        loop {
            let body = tokio::time::timeout(Duration::from_secs(5), frame::read(&mut self.runner))
                .await
                .expect("a frame in time")
                .expect("read")
                .expect("the channel is open");
            match decode_from_hub(&body).expect("a valid frame") {
                FromHub::Ping => {}
                other => return other,
            }
        }
    }

    async fn acked(&mut self) -> (uuid::Uuid, u64) {
        match self.receive().await {
            FromHub::Ack(ack) => (ack.run, ack.sequence),
            other => panic!("an ack, not {:?}", other.run()),
        }
    }

    async fn thread(&self, run: &str) -> Value {
        let read = self.bots.post(THREAD, json!({ "id": run })).await;
        read["data"]["agentThread"].clone()
    }

    async fn round(&self, minutes: i64) -> Round {
        self.starter.round(at(minutes)).await.expect("a round")
    }

    async fn active_run(&self, bot: &str) -> Value {
        let read = self.bots.post(STATE, json!({ "id": bot })).await;
        read["data"]["bot"]["activeRun"].clone()
    }

    /// Waits until the follower of the run settled its end.
    async fn settled(&self, bot: &str) {
        for _ in 0..200 {
            if self.active_run(bot).await.is_null() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("the run did not end");
    }
}

fn ready(runs: &[(&str, &str)]) -> Value {
    json!({
        "type": "ready", "protocol": 1, "runnerVersion": "0.9.3",
        "catalogue": [{"program": "codex", "version": "0.71.0"}],
        "installed": [{"program": "codex", "version": "0.71.0"}],
        "slots": 2,
        "limits": {"memoryMib": 4096, "processors": 2.0, "hostMemoryMib": 7820,
            "hostProcessors": 4, "freeDiskMib": 18000},
        "egress": "restricted",
        "runs": runs.iter().map(|(run, state)| json!({"run": run, "state": state, "lastSequence": 0})).collect::<Vec<_>>(),
    })
}

/// A bot of Codex on the hub, confirmed, with one time of its schedule that waits.
async fn waiting_bot(scene: &Scene, pool: &PgPool) -> String {
    let bot = hourly(&scene.bots, "hourly", None).await;
    confirm(&scene.bots, &bot).await;
    ticking(pool, &scene.bots, READY)
        .round(at(200))
        .await
        .expect("a tick");
    let waiting = triggers(&scene.bots, &bot).await;
    assert_eq!(waiting[0]["outcome"], "WAITING", "{waiting:?}");
    bot
}

async fn started(scene: &mut Scene) -> Box<anima_runner_channel::message::from_hub::Start> {
    match scene.receive().await {
        FromHub::Start(start) => start,
        other => panic!("a start, not {:?}", other.run()),
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_a_waiting_time_becomes_a_run_on_the_hub_runner_and_its_end_frees_the_bot(
    pool: PgPool,
) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;

    assert_eq!(scene.round(201).await.started, 1);
    let start = started(&mut scene).await;
    assert_eq!(start.kind, RunKind::BotRun);
    assert_eq!(start.access.as_str(), "full");
    assert!(start.prompt.expose().starts_with(INSTRUCTIONS));
    let workspace = start.workspace.as_ref().expect("a workspace");
    assert_eq!(workspace.repository, "https://github.com/acme/repo-1.git");
    assert_eq!(
        (workspace.base.as_str(), workspace.branch.clone()),
        ("main", format!("bot/hourly/{}", start.run))
    );
    assert_eq!(start.git.as_ref().expect("git").token.expose(), GIT_TOKEN);
    assert!(
        start
            .sign_in
            .bytes
            .expose()
            .windows(SIGN_IN.len())
            .any(|w| w == SIGN_IN.as_bytes())
    );
    assert_eq!(scene.active_run(&bot).await, json!(start.run.to_string()));
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(
        (shown[0]["outcome"].clone(), shown[0]["reason"].clone()),
        (json!("STARTED"), Value::Null)
    );
    assert_eq!(
        scene.round(202).await.started,
        0,
        "one run of a bot at a time"
    );

    let run = start.run.to_string();
    scene
        .send(&json!({"type": "state", "run": run, "state": "running"}))
        .await;
    let entry = json!({"sequence": 1, "content": {"change": "state", "state": "working"}});
    scene.send(&json!({"type": "events", "run": run, "sequence": 1, "summary": {}, "entries": [entry]})).await;
    assert_eq!(
        scene.acked().await,
        (start.run, 1),
        "a malformed batch is freed"
    );
    assert!(scene.thread(&run).await.is_null(), "and not stored");
    let summary = json!({"runnerId": run, "program": "codex", "state": "working", "title": "hourly",
        "startedAt": "2026-12-09T10:00:00Z", "activityAt": "2026-12-09T10:00:01Z", "revision": 1});
    scene.send(&json!({"type": "events", "run": run, "sequence": 1, "summary": summary, "entries": [entry]})).await;
    assert_eq!(scene.acked().await, (start.run, 1));
    let thread = scene.thread(&run).await;
    assert_eq!(
        (
            &thread["summary"]["onHub"],
            &thread["summary"]["deviceId"],
            &thread["lastSequence"]
        ),
        (&json!(true), &Value::Null, &json!("1")),
        "the events of a run on the hub are the entries of its thread (R-NEW-botruns): {thread}"
    );
    assert_eq!(thread["entries"][0]["content"]["state"], "working");
    let cleanup = json!({"home": "deleted", "workspace": "deleted", "signIn": "deleted"});
    let result = json!({"outcome": "succeeded", "seconds": 3, "cleanup": cleanup});
    scene
        .send(&json!({"type": "ended", "run": run, "result": result}))
        .await;
    scene.settled(&bot).await;
    assert_eq!(
        scene.github.revoked.load(Ordering::SeqCst),
        1,
        "the token ends with its run"
    );

    let audit: Vec<String> =
        sqlx::query_scalar("SELECT change::text FROM events.audit_log ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(
        audit
            .iter()
            .any(|entry| entry.contains("bot.run") && entry.contains(&run))
    );
    for secret in [GIT_TOKEN, SIGN_IN, INSTRUCTIONS] {
        assert!(
            audit.iter().all(|entry| !entry.contains(secret)),
            "{secret} in the audit log"
        );
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_k12_5_4_a_start_that_the_runner_refuses_waits_again(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    let start = started(&mut scene).await;
    let refused = json!({"type": "state", "run": start.run.to_string(), "state": "refused", "cause": "slots_full"});
    scene.send(&refused).await;
    scene.settled(&bot).await;
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(
        (shown[0]["outcome"].clone(), shown[0]["reason"].clone()),
        (json!("WAITING"), json!("RUNNER_NOT_READY"))
    );
    assert_eq!(scene.github.revoked.load(Ordering::SeqCst), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_thr_279_stop_bot_stops_the_run_on_the_hub_runner(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    let start = started(&mut scene).await;
    let stopped = scene.bots.post(STOP, json!({ "id": bot })).await;
    assert!(stopped["errors"].is_null(), "{stopped}");
    match scene.receive().await {
        FromHub::Stop(stop) => {
            assert_eq!((stop.run, stop.reason), (start.run, StopReason::BotStopped));
        }
        other => panic!("a stop, not {:?}", other.run()),
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_thr_265_an_event_that_waited_24_hours_is_refused(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let made = scene.bots.make("mentions", INSTRUCTIONS).await;
    let bot = made["id"].as_str().expect("a bot").to_owned();
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason) \
         VALUES (gen_random_uuid(), $1::uuid, 'mention', 'issue#3', $2, 'waiting', 'terms_not_confirmed')",
    )
    .bind(&bot)
    .bind(at(0))
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(scene.round(23 * 60).await.refused, 0);
    assert_eq!(scene.round(24 * 60).await.refused, 1);
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(
        (shown[0]["outcome"].clone(), shown[0]["reason"].clone()),
        (json!("REFUSED"), json!("WAITED_TOO_LONG"))
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th193_th198_2_an_edited_comment_refuses_its_trigger_at_once_with_edited(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    let mention: (uuid::Uuid,) = sqlx::query_as(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason) \
         VALUES (gen_random_uuid(), $1::uuid, 'mention', 'issue#3', $2, 'waiting', 'runner_not_ready') \
         RETURNING id",
    )
    .bind(&bot)
    .bind(at(100))
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO bots.events (bot_id, key, pending, trigger_id, at) VALUES ($1::uuid, 'comment:77', true, $2, $3)")
        .bind(&bot)
        .bind(mention.0)
        .bind(at(100))
        .execute(&pool)
        .await
        .unwrap();
    scene.github.edited.store(true, Ordering::SeqCst);

    assert_eq!(scene.round(201).await.started, 1, "the next trigger runs");
    let start = started(&mut scene).await;
    assert!(!start.prompt.expose().contains("an edited comment"));
    let shown = triggers(&scene.bots, &bot).await;
    let refused = shown
        .iter()
        .find(|t| t["reference"] == "issue#3")
        .expect("the mention");
    assert_eq!(
        (refused["outcome"].clone(), refused["reason"].clone()),
        (json!("REFUSED"), json!("EDITED")),
        "R-NEW-botruns: {shown:?}"
    );
}
