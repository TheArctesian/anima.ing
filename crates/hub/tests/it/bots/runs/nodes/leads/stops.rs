//! Stop everything (WKS-029, WKS-054 to WKS-057), with a computer that obeys, is off, or comes back.

mod below;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::super::{DEVICE, Thread, prompt, state, turn_started};
use super::{Desk, FOLDER, NEXT_RUNNER, RUNNER};
use crate::bots::PROJECT;

const STOP: &str = "mutation($id: ID!) { stopWorkstream(id: $id) { workstream { state revision } \
    stoppedThreadIds waitingThreadIds notStoppedThreadIds } }";
const PROMPT: &str =
    "mutation($input: AgentThreadPromptInput!) { sendAgentThreadPrompt(input: $input) { state } }";

impl Desk {
    async fn stops(&self) -> Value {
        let variables = json!({ "id": self.workstream });
        let stopped = self.scene.bots.post(STOP, variables).await;
        assert!(stopped["errors"].is_null(), "{stopped}");
        stopped["data"]["stopWorkstream"].clone()
    }

    async fn sets(&self, state: &str) {
        let query = "mutation($id: ID!, $revision: Int!, $state: WorkstreamState!) { \
            setWorkstreamState(id: $id, revision: $revision, state: $state) { id } }";
        let revision: i32 = sqlx::query_scalar("SELECT revision FROM workstreams.workstreams")
            .fetch_one(&self.pool)
            .await
            .unwrap();
        let variables = json!({"id": self.workstream, "revision": revision, "state": state});
        let set = self.scene.bots.post(query, variables).await;
        assert!(set["errors"].is_null(), "{set}");
    }

    /// The lead at work on its first turn.
    async fn at_work(&self) -> Thread {
        assert_eq!(self.wakes(1).await, 1);
        assert_eq!(self.scene.round(2).await.started, 1);
        let run = self.scene.active_run(&self.bot).await;
        let mut thread = self.node.takes(run.as_str().unwrap(), RUNNER).await;
        let begun = [prompt(), turn_started(), state("working")];
        self.node.says(&mut thread, "working", &begun).await;
        thread
    }

    /// The hub has heard nothing of the processes of the computer for a long time.
    async fn goes_off(&self) {
        sqlx::query(
            "UPDATE agent_threads.control_offers SET expires_at = now() - interval '1 day'",
        )
        .execute(&self.pool)
        .await
        .unwrap();
        sqlx::query("UPDATE agent_threads.start_offers SET expires_at = now() - interval '1 day'")
            .execute(&self.pool)
            .await
            .unwrap();
    }

    /// The computer shows the process `process` of `thread`.
    async fn shows(&self, thread: &Thread, process: &str, revision: i64) -> StatusCode {
        let control = json!({"device": DEVICE, "launch": thread.launch, "runner": thread.runner,
            "offer": {"process": process, "revision": revision, "actions": ["prompt", "stop"],
                "stopTargets": [{"kind": "end", "process": process}], "requests": []}});
        self.node.post("/work/v1/thread-control", control).await.0
    }

    async fn waits_for_a_command(&self) -> bool {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT FROM agent_threads.remote_commands \
             WHERE state IN ('waiting', 'delivered'))",
        )
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }
}

fn threads(stop: &Value) -> (Value, Value, Value) {
    let of = |name: &str| stop[name].clone();
    (
        of("stoppedThreadIds"),
        of("waitingThreadIds"),
        of("notStoppedThreadIds"),
    )
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_054_the_lead_at_work_gets_the_stop_and_the_workstream_is_paused(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let thread = led.at_work().await;

    let stop = led.stops().await;

    assert_eq!(stop["workstream"]["state"], "PAUSED");
    assert_eq!(threads(&stop), (json!([thread.id]), json!([]), json!([])));
    let again = led.stops().await;
    assert_eq!(again, stop, "a repeat changes nothing");
    let given = led.node.obeys("stop").await;
    assert_eq!(
        given["target"],
        json!({"kind": "end", "process": "process-1"})
    );
    let after = led.stops().await;
    assert_eq!(threads(&after), (json!([]), json!([]), json!([])));
    assert_eq!(led.wakes(20).await, 0, "nothing new starts");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_055_a_computer_that_is_off_gets_the_stop_when_it_is_back(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let thread = led.at_work().await;
    led.goes_off().await;

    let stop = led.stops().await;

    assert_eq!(threads(&stop), (json!([]), json!([thread.id]), json!([])));
    assert!(!led.waits_for_a_command().await, "nothing that can expire");
    led.sets("ACTIVE").await;
    let shown = led.shows(&thread, "process-2", 2).await;
    assert_eq!(shown, StatusCode::NO_CONTENT);
    let given = led.node.obeys("stop").await;
    assert_eq!(
        given["target"],
        json!({"kind": "end", "process": "process-2"})
    );
    let started_by_hand = led.shows(&thread, "process-3", 3).await;
    assert_eq!(started_by_hand, StatusCode::NOT_FOUND, "the stop is over");
    assert!(!led.waits_for_a_command().await);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_055_a_stop_that_was_too_late_is_given_again_for_the_new_process(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let thread = led.at_work().await;
    led.stops().await;
    let ask = json!({ "device": DEVICE });
    let (_, waiting) = led.node.post("/work/v1/commands", ask).await;
    let stale = json!({"id": waiting["commands"][0]["id"], "outcome": "refused",
        "cause": "target_stale"});
    led.node.post("/work/v1/command-result", stale).await;
    led.shows(&thread, "process-2", 2).await;
    sqlx::query(
        "UPDATE agent_threads.remote_commands SET closed_at = closed_at - interval '1 minute' \
         WHERE kind = 'stop'",
    )
    .execute(&pool)
    .await
    .unwrap();

    let given = led.node.obeys("stop").await;

    assert_eq!(
        given["target"],
        json!({"kind": "end", "process": "process-2"})
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_054_a_launch_that_no_computer_claimed_never_starts(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    led.wakes(1).await;
    assert_eq!(led.scene.round(2).await.started, 1);

    let stop = led.stops().await;
    led.sets("ACTIVE").await;

    assert_eq!(threads(&stop), (json!([]), json!([]), json!([])));
    assert_eq!(led.node.claim().await.0, StatusCode::NO_CONTENT);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_056_a_claimed_launch_gets_no_permission_after_the_stop(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    led.wakes(1).await;
    led.scene.round(2).await;
    let launch = led.scene.active_run(&led.bot).await;
    let (status, work) = led.node.claim().await;
    assert_eq!(status, StatusCode::OK, "{work}");
    led.stops().await;
    led.sets("ACTIVE").await;

    let asked = json!({"device": DEVICE, "launch": launch, "work": work["id"], "attempt": 1,
        "runner": RUNNER});
    let (status, denied) = led.node.post("/work/v1/thread-dispatch", asked).await;

    assert_ne!(status, StatusCode::OK, "{denied}");
    assert_eq!(denied["error"], "target_unavailable");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_056_a_stopped_thread_gets_no_prompt(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let thread = led.at_work().await;
    led.goes_off().await;
    led.stops().await;
    led.shows(&thread, "process-1", 2).await;

    let input = json!({"command": "more-1", "thread": thread.id, "prompt": "Go on."});
    let sent = led
        .node
        .hub
        .operate(PROMPT, json!({ "input": input }))
        .await;

    let said = sent["errors"][0]["message"].as_str().unwrap_or_default();
    assert!(said.contains("was stopped"), "{sent}");
    led.node.obeys("stop").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_055_a_thread_that_stopped_by_itself_ends_the_stop(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let mut thread = led.at_work().await;
    led.goes_off().await;
    led.stops().await;
    led.node
        .says(&mut thread, "stopped", &[state("stopped")])
        .await;
    led.stops().await;

    let again = led.shows(&thread, "process-2", 2).await;

    assert_eq!(again, StatusCode::NOT_FOUND, "a person started it again");
    assert!(!led.waits_for_a_command().await);
}

/// A computer can take a stop and never say what became of it. The hub gives it again, with a new ID.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_055_a_stop_with_no_answer_is_given_again(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    led.at_work().await;
    led.stops().await;
    let ask = || {
        led.node
            .post("/work/v1/commands", json!({ "device": DEVICE }))
    };
    let first = ask().await.1["commands"][0]["id"].clone();
    assert_eq!(
        ask().await.1["commands"][0]["id"],
        first,
        "it can still answer"
    );
    sqlx::query(
        "UPDATE agent_threads.remote_commands \
         SET created_at = created_at, delivered_at = delivered_at - interval '2 minutes' \
         WHERE kind = 'stop'",
    )
    .execute(&pool)
    .await
    .unwrap();
    led.stops().await;
    sqlx::query(
        "UPDATE agent_threads.remote_commands SET closed_at = closed_at - interval '1 minute' \
         WHERE kind = 'stop'",
    )
    .execute(&pool)
    .await
    .unwrap();

    let next = ask().await.1["commands"][0]["id"].clone();

    assert!(next.is_string() && next != first, "{next}");
}

/// A thread at rest gets its stop too, and no list names it (WKS-057).
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_057_a_thread_at_rest_is_stopped_and_not_named(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let mut thread = led.at_work().await;
    led.node.says(&mut thread, "idle", &[state("idle")]).await;
    let stop = led.stops().await;
    assert_eq!(threads(&stop), (json!([]), json!([]), json!([])));
    led.node.obeys("stop").await;
}

/// A computer that does not answer for one agent still gets the stop of the next one.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_055_a_stop_with_no_answer_does_not_hold_back_the_next_one(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    led.at_work().await;
    let launch = Uuid::now_v7();
    let start =
        "mutation($input: AgentThreadStartInput!) { startAgentThread(input: $input) { state } }";
    let input = json!({"input": { "launch": launch, "device": DEVICE, "project": PROJECT,
        "folder": FOLDER, "program": "codex", "access": "ask", "prompt": "Lead too." }});
    led.node.hub.operate(start, input).await;
    led.node.takes(&launch.to_string(), NEXT_RUNNER).await;
    sqlx::query(
        "INSERT INTO workstreams.lead_runs (run, workstream_id, started_at) \
         VALUES ($1, $2::uuid, now())",
    )
    .bind(launch)
    .bind(led.workstream.as_str())
    .execute(&pool)
    .await
    .unwrap();
    led.stops().await;

    let ask = || {
        led.node
            .post("/work/v1/commands", json!({ "device": DEVICE }))
    };
    let first = ask().await.1["commands"][0]["launch"].clone();
    let second = ask().await.1["commands"][0]["launch"].clone();

    assert!(first.is_string() && second.is_string());
    assert_ne!(first, second);
}
