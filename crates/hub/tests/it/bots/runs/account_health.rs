//! Task TH256: what the end of a run says of its account, the one notification, and the test of an
//! account (THR-345 to THR-347), with the runner played by the test.

use anima_hub::fleet::bots::model::Program;
use anima_runner_channel::message::{FromHub, RunKind, from_hub::Start};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Scene, started, waiting_bot};
use crate::bots::{DEVICE, plant, schedule::pauses};

const ACCOUNTS: &str = "query { hubAgentAccounts(program: \"codex\") \
    { id label state failure lastWorkedAt lastFailedAt testing } }";
const TEST: &str = "mutation($id: ID!) { testHubAgentAccount(id: $id) { state testing } }";
const START: &str = "mutation($input: AgentSessionStartInput!) { startAgentSession(input: $input) \
    { launch } }";

impl Scene {
    async fn account(&self) -> Value {
        let read = self.bots.post(ACCOUNTS, json!({})).await;
        read["data"]["hubAgentAccounts"][0].clone()
    }

    /// The account once `done` holds of it.
    async fn account_until(&self, done: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..200 {
            let account = self.account().await;
            if done(&account) {
                return account;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        panic!("not reached: {}", self.account().await);
    }

    async fn ends(&mut self, run: Uuid, (outcome, cause): (&str, Option<&str>)) {
        let cleanup = json!({"home": "deleted", "workspace": "deleted", "signIn": "deleted"});
        self.send(&json!({"type": "ended", "run": run, "result":
            {"outcome": outcome, "cause": cause, "seconds": 3, "cleanup": cleanup}}))
            .await;
    }

    async fn test(&self, id: &str) -> Value {
        self.bots.post(TEST, json!({ "id": id })).await
    }

    /// Starts a test of the account and gives its frame.
    async fn tests(&mut self, id: &str) -> Box<Start> {
        let answer = self.test(id).await;
        assert_eq!(
            answer["data"]["testHubAgentAccount"]["testing"], true,
            "{answer}"
        );
        started(self).await
    }
}

/// Lets the next test of each account start: the last one was long ago.
async fn a_minute_later(pool: &PgPool) {
    sqlx::query("UPDATE bots.agent_accounts SET tested_at = tested_at - interval '1 minute'")
        .execute(pool)
        .await
        .unwrap();
}

async fn notices(pool: &PgPool) -> Vec<Value> {
    pauses::notices(pool, "agent_account").await
}

async fn audited(pool: &PgPool, action: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM events.audit_log WHERE change ->> 'action' = $1")
        .bind(action)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_345_a_run_that_completed_shows_that_its_account_works(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.account().await["state"], "NOT_USED");
    assert_eq!(scene.round(201).await.started, 1);
    let run = started(&mut scene).await.run;
    scene.ends(run, ("succeeded", None)).await;
    scene.settled(&bot).await;
    let account = scene.account().await;
    assert_eq!(account["state"], "WORKING", "{account}");
    assert!(account["lastWorkedAt"].is_string(), "{account}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_346_a_refusal_marks_the_account_once_and_names_the_bots_that_wait(pool: PgPool) {
    pauses::channel(&pool).await;
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    assert_eq!(scene.round(201).await.started, 1);
    let run = started(&mut scene).await.run;
    scene.ends(run, ("failed", Some("sign_in_refused"))).await;
    scene.settled(&bot).await;
    let account = scene.account().await;
    assert_eq!(
        (&account["state"], &account["failure"]),
        (&json!("NEEDS_SIGN_IN"), &json!("REFUSED"))
    );
    let told = notices(&pool).await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0]["title"], "Codex needs a new sign-in");
    let body = told[0]["body"].as_str().unwrap();
    assert!(
        body.contains("Account 1") && body.contains("hourly"),
        "{body}"
    );
    assert_eq!(audited(&pool, "agent.account.refused").await, 1);

    let id = account["id"].as_str().unwrap();
    let run = scene.tests(id).await.run;
    scene.ends(run, ("failed", Some("sign_in_refused"))).await;
    scene
        .account_until(|account| account["testing"] == false)
        .await;
    assert_eq!(
        notices(&pool).await.len(),
        1,
        "the same state tells nothing"
    );
    assert_eq!(audited(&pool, "agent.account.refused").await, 1);

    a_minute_later(&pool).await;
    let run = scene.tests(id).await.run;
    scene.ends(run, ("succeeded", None)).await;
    let account = scene
        .account_until(|account| account["testing"] == false)
        .await;
    assert_eq!(account["state"], "WORKING", "its bots go on: {account}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_345_an_end_that_is_not_of_the_account_changes_nothing(pool: PgPool) {
    pauses::channel(&pool).await;
    let mut scene = Scene::new(&pool).await;
    let id = scene.account().await["id"].as_str().unwrap().to_owned();
    for end in [
        ("stopped", Some("timed_out")),
        ("failed", Some("step_failed")),
        ("stopped", Some("limit_disk")),
    ] {
        let run = scene.tests(&id).await.run;
        scene.ends(run, end).await;
        let account = scene
            .account_until(|account| account["testing"] == false)
            .await;
        assert_eq!(account["state"], "NOT_USED", "{end:?}");
        a_minute_later(&pool).await;
    }
    assert_eq!(notices(&pool).await, Vec::<Value>::new());
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_345_a_late_failure_of_an_old_sign_in_does_not_mark_the_new_one(pool: PgPool) {
    pauses::channel(&pool).await;
    let mut scene = Scene::new(&pool).await;
    let id = scene.account().await["id"].as_str().unwrap().to_owned();
    let run = scene.tests(&id).await.run;
    sqlx::query("UPDATE bots.agent_accounts SET signed_in_at = signed_in_at + interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();
    scene.ends(run, ("failed", Some("sign_in_refused"))).await;
    let account = scene
        .account_until(|account| account["testing"] == false)
        .await;
    assert_eq!(account["state"], "NOT_USED", "{account}");
    assert_eq!(notices(&pool).await, Vec::<Value>::new());
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_347_a_test_is_one_small_run_and_only_one_at_a_time(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let id = scene.account().await["id"].as_str().unwrap().to_owned();
    let start = scene.tests(&id).await;
    assert_eq!(start.kind, RunKind::Check);
    assert_eq!(start.access.as_str(), "ask");
    assert_eq!(start.prompt.expose(), "Reply with OK.");
    assert!(start.workspace.is_none() && start.git.is_none());
    assert_eq!(start.limits.seconds, 90);

    let twice = scene.test(&id).await;
    assert_eq!(
        twice["errors"][0]["extensions"]["code"], "CONFLICT",
        "{twice}"
    );
    scene.ends(start.run, ("succeeded", None)).await;
    scene
        .account_until(|account| account["testing"] == false)
        .await;
    let soon = scene.test(&id).await;
    assert_eq!(
        soon["errors"][0]["extensions"]["code"], "CONFLICT",
        "within a minute: {soon}"
    );
    assert_eq!(audited(&pool, "agent.account.test").await, 1);
    let threads: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_threads.summaries")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(threads, 0, "a test makes no thread");
    let unknown = scene.test(&Uuid::now_v7().to_string()).await;
    assert_eq!(unknown["errors"][0]["extensions"]["code"], "NOT_FOUND");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_345_each_turn_of_a_session_and_a_refusal_in_it_count(pool: PgPool) {
    pauses::channel(&pool).await;
    let mut scene = Scene::new(&pool).await;
    let input = json!({ "input": { "launch": Uuid::now_v7(), "program": "codex",
        "project": "github.com/acme/repo-1", "prompt": "th256" } });
    let answer = scene.bots.post(START, input).await;
    assert!(answer["errors"].is_null(), "{answer}");
    let run = started(&mut scene).await.run;
    let summary = json!({"runnerId": run, "program": "codex", "state": "idle", "title": "session",
        "startedAt": "2026-12-09T10:00:00Z", "activityAt": "2026-12-09T10:00:01Z", "revision": 1});
    let ended = json!({"sequence": 1, "content": {"change": "said",
        "event": {"kind": "turn_ended", "outcome": "completed"}}});
    scene
        .send(&json!({"type": "events", "run": run, "sequence": 1, "summary": summary, "entries": [ended]}))
        .await;
    assert_eq!(scene.acked().await, (run, 1));
    scene
        .account_until(|account| account["state"] == "WORKING")
        .await;
    scene.ends(run, ("failed", Some("sign_in_refused"))).await;
    let account = scene
        .account_until(|account| account["state"] == "NEEDS_SIGN_IN")
        .await;
    assert_eq!(account["failure"], "REFUSED");
    assert_eq!(notices(&pool).await.len(), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_347_a_test_of_a_program_that_is_missing_asks_for_one_install(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    plant(&pool, Program::ClaudeCode, DEVICE, b"harness").await;
    let read = scene
        .bots
        .post(
            "{ hubAgentAccounts(program: \"claude_code\") { id } }",
            json!({}),
        )
        .await;
    let missing = read["data"]["hubAgentAccounts"][0]["id"].as_str().unwrap();
    for _ in 0..3 {
        let refused = scene.test(missing).await;
        assert_eq!(
            refused["errors"][0]["extensions"]["code"], "UNAVAILABLE",
            "{refused}"
        );
    }
    let id = scene.account().await["id"].as_str().unwrap().to_owned();
    scene.test(&id).await;
    assert!(matches!(scene.receive().await, FromHub::Install(_)));
    assert!(matches!(scene.receive().await, FromHub::Start(_)));
}
