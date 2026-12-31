//! The threads that a stopped agent started itself (WKS-057, WKS-058).

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::super::super::{
    END, Thread,
    children::{CHILD, child, starts},
    prompt, state,
};
use super::{DEVICE, Desk, FOLDER, PROJECT, threads};

impl Desk {
    /// The Anima.ing of the computer says that it ends a thread with each thread below it.
    async fn ends_trees(&self) {
        self.claims(true).await;
    }

    async fn claims(&self, tree_stops: bool) {
        let offer = json!({
            "device": DEVICE, "switch": "on", "threads": "on", "types": ["agent_thread"],
            "kinds": ["person"], "os": "linux", "architecture": "x86_64",
            "free": {"slots": 0, "memoryBytes": 0, "diskBytes": 0}, "treeStops": tree_stops,
            "threadTargets": [{"project": PROJECT, "folder": FOLDER, "program": "codex"}]
        });
        let (status, _) = self.node.post("/work/v1/claim", offer).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    /// The computer refuses the command that it gets next.
    async fn refuses(&self, cause: &str) {
        let ask = json!({ "device": DEVICE });
        let (_, given) = self.node.post("/work/v1/commands", ask).await;
        assert_eq!(
            given["commands"][0]["payload"],
            json!({"kind": "stop_tree"})
        );
        let refused =
            json!({"id": given["commands"][0]["id"], "outcome": "refused", "cause": cause});
        self.node.post("/work/v1/command-result", refused).await;
    }

    /// The person ends `thread` alone.
    async fn asks_to_end(&self, thread: &Thread) {
        let input = json!({"command": "end-1", "thread": thread.id,
            "target": {"kind": "end", "process": "process-1"}});
        let asked = self.node.hub.operate(END, json!({ "input": input })).await;
        assert!(asked["errors"].is_null(), "{asked}");
    }

    /// The lead at work, and a child at work that its agent started.
    async fn with_a_child(&self) -> (Thread, Thread) {
        let mut lead = self.at_work().await;
        let mut son = child(CHILD);
        self.node.says(&mut lead, "working", &starts(CHILD)).await;
        let begun = [prompt(), state("working")];
        self.node.says(&mut son, "working", &begun).await;
        (lead, son)
    }
}

/// The time after which the hub gives a refused stop again.
async fn later(pool: &PgPool) {
    sqlx::query(
        "UPDATE agent_threads.remote_commands SET closed_at = closed_at - interval '1 minute' \
         WHERE kind = 'stop'",
    )
    .execute(pool)
    .await
    .unwrap();
}

fn end() -> Value {
    json!({"kind": "stop", "target": {"kind": "end", "process": "process-1"}})
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_the_stop_ends_the_threads_that_the_agent_started(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let (lead, mut son) = led.with_a_child().await;
    led.ends_trees().await;

    let stop = led.stops().await;

    let both = json!([lead.id, son.id]);
    assert_eq!(threads(&stop), (both, json!([]), json!([])));
    led.node.obeys("stop_tree").await;
    led.node
        .says(&mut son, "stopped", &[state("stopped")])
        .await;
    let after = led.stops().await;
    assert_eq!(threads(&after), (json!([]), json!([]), json!([])));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_a_child_waits_with_its_parent_for_a_computer_that_is_off(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let (mut lead, son) = led.with_a_child().await;
    led.ends_trees().await;
    led.node.says(&mut lead, "idle", &[state("idle")]).await;
    led.goes_off().await;

    let stop = led.stops().await;

    let waits = json!([son.id]);
    assert_eq!(threads(&stop), (json!([]), waits, json!([])));
}

/// An older Anima.ing refuses a member that it does not know, and leaves the children alone.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_an_older_computer_gets_the_plain_stop_and_its_child_is_named(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let (lead, son) = led.with_a_child().await;

    let stop = led.stops().await;

    let by_hand = json!([son.id]);
    assert_eq!(
        threads(&stop),
        (json!([lead.id]), json!([]), by_hand.clone())
    );
    assert_eq!(led.node.obeys("stop").await, end());
    let after = led.stops().await;
    assert_eq!(threads(&after), (json!([]), json!([]), by_hand));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_a_child_of_an_agent_that_ended_before_is_stopped(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let (mut lead, mut son) = led.with_a_child().await;
    led.ends_trees().await;
    led.node
        .says(&mut lead, "stopped", &[state("stopped")])
        .await;

    let stop = led.stops().await;

    assert_eq!(threads(&stop), (json!([son.id]), json!([]), json!([])));
    led.node.obeys("stop_tree").await;
    led.node
        .says(&mut son, "stopped", &[state("stopped")])
        .await;
    led.stops().await;
    assert!(!led.waits_for_a_command().await, "nothing is left to stop");
}

/// The agent can end by itself before its computer is back. Its children still get their stop.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_a_child_is_stopped_when_its_agent_ended_while_the_stop_waited(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let (mut lead, son) = led.with_a_child().await;
    led.ends_trees().await;
    led.goes_off().await;
    let stop = led.stops().await;
    let both = json!([lead.id, son.id]);
    assert_eq!(threads(&stop), (json!([]), both, json!([])));

    led.node
        .says(&mut lead, "stopped", &[state("stopped")])
        .await;

    led.node.obeys("stop_tree").await;
}

/// The person ended the agent alone at the same time: the answer to that stop does not end the other one.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_an_ordinary_stop_that_was_first_does_not_save_the_children(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let (lead, _) = led.with_a_child().await;
    led.ends_trees().await;
    led.asks_to_end(&lead).await;
    let ask = json!({ "device": DEVICE });
    let (_, first) = led.node.post("/work/v1/commands", ask).await;
    assert_eq!(first["commands"][0]["payload"], end());
    led.stops().await;

    let done = json!({"id": first["commands"][0]["id"], "outcome": "recorded", "cause": null});
    led.node.post("/work/v1/command-result", done).await;

    led.node.obeys("stop_tree").await;
}

/// The person installs the new Anima.ing after the plain stop, and stops everything again.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_a_repeat_after_an_update_of_the_computer_stops_the_child(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let (_, son) = led.with_a_child().await;
    led.stops().await;
    led.node.obeys("stop").await;
    led.ends_trees().await;

    let again = led.stops().await;

    assert_eq!(threads(&again), (json!([son.id]), json!([]), json!([])));
    led.node.obeys("stop_tree").await;
}

/// A computer that refuses the end of the tree still gets the ordinary stop of the agent.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_after_a_refusal_the_agent_gets_its_ordinary_stop(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let (lead, son) = led.with_a_child().await;
    led.ends_trees().await;
    led.stops().await;
    led.refuses("thread_unknown").await;
    later(&pool).await;

    let again = led.stops().await;

    // The computer cannot find the child any more.
    let lists = (json!([lead.id]), json!([]), json!([son.id]));
    assert_eq!(threads(&again), lists);
    assert_eq!(led.node.obeys("stop").await, end());
}

/// The stop of one thread by the person keeps its children, as before.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_an_ordinary_stop_keeps_the_children(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let (lead, _) = led.with_a_child().await;
    led.ends_trees().await;
    led.asks_to_end(&lead).await;

    assert_eq!(led.node.obeys("stop").await, end());
}

/// The person took the folder out of the sharing, and puts it back.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_the_stop_comes_again_after_its_folder_was_not_permitted(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    led.with_a_child().await;
    led.ends_trees().await;
    led.stops().await;
    led.refuses("folder_not_permitted").await;
    later(&pool).await;

    led.node.obeys("stop_tree").await;
}

/// The person puts an older Anima.ing on the computer while the stop waits for it.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn wks_058_a_computer_that_went_back_to_an_older_version_gets_the_ordinary_stop(
    pool: PgPool,
) {
    let led = Desk::new(&pool, true).await;
    led.with_a_child().await;
    led.ends_trees().await;
    led.stops().await;
    led.claims(false).await;

    assert_eq!(led.node.obeys("stop").await, end());
}
