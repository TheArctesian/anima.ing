//! A settle or a snooze reaches the device of the thread and each other client (TH61, K8 Sections
//! 4.1 and 8.2), and a hub names the programs whose threads it keeps.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{RUNNER_ID, summaries};
use crate::daemon::{
    batches::{cpu_batch, time},
    harness::{Daemons, PERMITTED, PVE_01, pushing_now},
};

const MARK: &str = "mutation($thread: ID!, $change: AgentThreadMarkInput!) {
    markAgentThread(thread: $thread, change: $change) { marks { settledAt snoozedUntil } } }";
const LIST: &str =
    "{ agentThreads { nodes { id program activityAt promptedAt marks { settledAt } } } }";

struct Device {
    hub: Daemons,
    token: String,
    now: DateTime<Utc>,
}

impl Device {
    async fn enrolled(pool: &PgPool) -> Self {
        let now = pushing_now(pool).await;
        let hub = Daemons::at(pool, now).await;
        let token = hub.token_for(PVE_01).await;
        Self { hub, token, now }
    }

    /// Pushes the thread at `revision` with `extra` members, and gives the answer.
    async fn push(&self, revision: i64, extra: &Value) -> Value {
        let mut batch = cpu_batch(PVE_01, self.now, 5.0);
        batch["agentThreads"] = summaries(&time(self.now), revision, 1, "Login fix");
        let row = batch["agentThreads"]["summaries"][0]
            .as_object_mut()
            .unwrap();
        row.extend(extra.as_object().unwrap().clone());
        let (status, body) = self.hub.push(&self.token, &batch).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        serde_json::from_str(&body).unwrap()
    }

    async fn listed(&self) -> Value {
        let page = self.hub.operate(LIST, json!({})).await;
        page["data"]["agentThreads"]["nodes"][0].clone()
    }

    async fn mark(&self, thread: &Value, change: Value) -> Value {
        let variables = json!({ "thread": thread, "change": change });
        self.hub.operate(MARK, variables).await
    }

    /// The same settle in a request that declares an AI agent (LOG-016).
    async fn settle_as_agent(&self, thread: &Value) -> Value {
        let variables = json!({ "thread": thread, "change": { "kind": "SETTLE" } });
        let body = json!({ "query": MARK, "variables": variables }).to_string();
        let request = Request::post("/graphql")
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::AUTHORIZATION,
                format!("Bearer {}", self.hub.operator),
            )
            .header("anima-actor", "agent")
            .body(Body::from(body))
            .unwrap();
        let (_, answer) = self.hub.send(request, PERMITTED).await;
        serde_json::from_str(&answer).unwrap()
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th61_a_settle_waits_for_its_device_until_the_device_holds_it(pool: PgPool) {
    let device = Device::enrolled(&pool).await;
    let first = device.push(1, &json!({ "marks": {} })).await;
    assert_eq!(first["threadMarks"], Value::Null);
    let id = device.listed().await["id"].clone();

    let settled = device.mark(&id, json!({ "kind": "SETTLE" })).await;
    let at = settled["data"]["markAgentThread"]["marks"]["settledAt"].clone();
    assert!(at.is_string(), "{settled}");

    // The device has not read the mark yet: its old list does not undo it, and the hub asks.
    let asked = device.push(2, &json!({ "marks": {} })).await["threadMarks"].clone();
    assert_eq!(asked[0]["runnerId"], RUNNER_ID);
    assert_eq!(device.listed().await["marks"]["settledAt"], at);

    let held = device.push(3, &json!({ "marks": asked[0]["marks"] })).await;
    assert_eq!(held["threadMarks"], Value::Null);
    assert_eq!(device.listed().await["marks"]["settledAt"], at);

    // The person takes it back at the device.
    let later = time(Utc::now() + TimeDelta::minutes(1));
    device
        .push(4, &json!({ "marks": { "unsettledAt": later } }))
        .await;
    assert_eq!(device.listed().await["marks"]["settledAt"], Value::Null);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th61_a_mark_holds_for_a_device_that_sends_none_and_a_bad_snooze_is_refused(pool: PgPool) {
    let device = Device::enrolled(&pool).await;
    device.push(1, &json!({})).await;
    let id = device.listed().await["id"].clone();
    device.mark(&id, json!({ "kind": "SETTLE" })).await;
    device.push(2, &json!({})).await;
    assert!(device.listed().await["marks"]["settledAt"].is_string());

    let far = time(Utc::now() + TimeDelta::days(31));
    for change in [
        json!({ "kind": "SNOOZE" }),
        json!({ "kind": "SNOOZE", "until": far }),
        json!({ "kind": "SETTLE", "until": far }),
    ] {
        let refused = device.mark(&id, change).await;
        assert_eq!(
            refused["errors"][0]["extensions"]["code"], "VALIDATION",
            "{refused}"
        );
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th61_an_ai_agent_cannot_settle_a_thread(pool: PgPool) {
    let device = Device::enrolled(&pool).await;
    device.push(1, &json!({})).await;
    let id = device.listed().await["id"].clone();
    let refused = device.settle_as_agent(&id).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{refused}"
    );
    assert_eq!(device.listed().await["marks"]["settledAt"], Value::Null);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th61_a_mark_that_waited_for_30_days_gives_way_to_the_device(pool: PgPool) {
    let device = Device::enrolled(&pool).await;
    device.push(1, &json!({ "marks": {} })).await;
    let id = device.listed().await["id"].clone();
    device.mark(&id, json!({ "kind": "SETTLE" })).await;
    sqlx::query("UPDATE agent_threads.summaries SET marks_asked_at = $1")
        .bind(device.now - TimeDelta::days(31))
        .execute(&pool)
        .await
        .unwrap();

    let snoozed = time(device.now - TimeDelta::days(40));
    let own = json!({ "marks": { "snoozedAt": snoozed, "snoozedUntil": time(device.now) } });
    assert_eq!(device.push(2, &own).await["threadMarks"], Value::Null);
    assert_eq!(device.listed().await["marks"]["settledAt"], Value::Null);
}

/// A runner of before the times of the prompt names the start of a thread after its restart.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th61_the_newest_work_of_a_thread_does_not_move_back(pool: PgPool) {
    let device = Device::enrolled(&pool).await;
    let (started, worked) = (
        time(device.now - TimeDelta::days(10)),
        time(device.now - TimeDelta::days(1)),
    );
    let used = json!({ "startedAt": started, "activityAt": worked, "promptedAt": worked });
    device.push(1, &used).await;
    let before = device.listed().await;
    let forgot = json!({ "startedAt": started, "activityAt": started });
    device.push(2, &forgot).await;
    let after = device.listed().await;
    assert_eq!(after["activityAt"], before["activityAt"]);
    assert_eq!(after["promptedAt"], before["promptedAt"]);
}

/// A daemon of before `promptedAt` says only the state of a thread.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th61_only_a_thread_that_leaves_its_rest_was_prompted(pool: PgPool) {
    let device = Device::enrolled(&pool).await;
    let ago = |hours| device.now - TimeDelta::hours(hours);
    let in_state = |state: &str, hours| json!({ "state": state, "startedAt": time(ago(9)), "activityAt": time(ago(hours)) });
    let prompted = |thread: &Value| -> DateTime<Utc> {
        thread["promptedAt"].as_str().unwrap().parse().unwrap()
    };

    device.push(1, &in_state("needs_you", 8)).await;
    for (revision, state) in [(2, "working"), (3, "unknown"), (4, "working"), (5, "idle")] {
        let hours = 9 - revision;
        device.push(revision, &in_state(state, hours)).await;
        assert_eq!(prompted(&device.listed().await), ago(9), "{state}");
    }
    // A prompt can ask before the daemon sees the thread work.
    device.push(6, &in_state("needs_you", 1)).await;
    assert_eq!(prompted(&device.listed().await), ago(1));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th61_a_device_whose_clock_ran_ahead_does_not_hold_its_thread_first(pool: PgPool) {
    let device = Device::enrolled(&pool).await;
    let ahead = time(device.now + TimeDelta::days(2));
    let early = json!({ "startedAt": ahead, "activityAt": ahead });
    device.push(1, &early).await;
    let listed = device.listed().await;
    let shown: DateTime<Utc> = listed["activityAt"].as_str().unwrap().parse().unwrap();
    assert!(shown <= Utc::now(), "{listed}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th21_the_hub_names_its_programs_and_keeps_a_thread_of_grok(pool: PgPool) {
    let device = Device::enrolled(&pool).await;
    let answer = device.push(1, &json!({ "program": "grok" })).await;
    assert_eq!(
        answer["threadPrograms"],
        json!(["claude_code", "codex", "grok"])
    );
    assert_eq!(device.listed().await["program"], "grok");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th21_the_history_of_a_thread_pages_back_to_its_start(pool: PgPool) {
    const HISTORY: &str = "query($id: ID!, $before: String!) {
        agentThreadHistory(id: $id, beforeSequence: $before) { sequence } }";
    let device = Device::enrolled(&pool).await;
    device.push(1, &json!({})).await;
    let id = device.listed().await["id"].clone();
    sqlx::query(
        "INSERT INTO agent_threads.entries (thread_id, sequence, content)
         SELECT $1::uuid, n, '{}' FROM generate_series(1, 100) AS n",
    )
    .bind(id.as_str().unwrap())
    .execute(&pool)
    .await
    .unwrap();

    let mut before = "101".to_owned();
    let mut pages = Vec::new();
    loop {
        let page = device
            .hub
            .operate(HISTORY, json!({ "id": id, "before": before }))
            .await;
        let entries = page["data"]["agentThreadHistory"]
            .as_array()
            .unwrap()
            .clone();
        let Some(first) = entries.first() else { break };
        first["sequence"].as_str().unwrap().clone_into(&mut before);
        let last = entries.last().unwrap()["sequence"].clone();
        pages.push((before.clone(), last, entries.len()));
    }
    assert_eq!(
        pages,
        [
            ("37".to_owned(), json!("100"), 64),
            ("1".to_owned(), json!("36"), 36),
        ]
    );
}
