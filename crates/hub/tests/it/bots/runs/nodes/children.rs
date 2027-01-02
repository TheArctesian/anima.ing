//! A run on a node that started a child does not end while the child works, or before the report
//! of the child was a turn of the run (THR-068, THR-265).

use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{DONE, Node, Thread, message, prompt, state, turn_ended, working};

pub(super) const CHILD: &str = "00000000-0000-4000-8000-000000000041";
const GRANDCHILD: &str = "00000000-0000-4000-8000-000000000042";

/// The entries of a start of the child `child`: the call as Codex names it, and the answer of the
/// runner.
pub(super) fn starts(child: &str) -> [Value; 2] {
    let id = format!("call-{child}");
    [
        json!({"change": "said", "event": {"kind": "tool_call", "id": id, "name": "mcp",
            "input": "anima_thread_0a1b2c anima_thread_start", "parent": null}}),
        json!({"change": "said", "event": {"kind": "tool_output", "id": id, "failed": false,
            "output": json!({"thread": child, "state": "starting"}).to_string(),
            "decided_by": null}}),
    ]
}

/// The same call, as Claude Code names it, which the runner refused.
fn refused_start() -> [Value; 2] {
    [
        json!({"change": "said", "event": {"kind": "tool_call", "id": "call-0",
            "name": "mcp__anima_thread_0a1b2c__anima_thread_start", "input": "{}",
            "parent": null}}),
        json!({"change": "said", "event": {"kind": "tool_output", "id": "call-0", "failed": true,
            "output": "The runner refused the start.", "decided_by": null}}),
    ]
}

pub(super) fn child(runner: &'static str) -> Thread {
    Thread {
        launch: String::new(),
        runner,
        id: String::new(),
        sent: 0,
        revision: 0,
        tools: Value::Null,
        prompt: Value::Null,
    }
}

/// `thread` ends a turn that says `text`, a second after the last thing on the node.
async fn turn(node: &Node, thread: &mut Thread, text: &str) {
    node.hub.clock.advance(TimeDelta::seconds(1));
    let said = [
        prompt(),
        message(text),
        turn_ended("completed"),
        state("idle"),
    ];
    node.says(thread, "idle", &said).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_265_a_run_on_a_node_waits_for_its_children_and_their_reports(pool: PgPool) {
    let (scene, node, _, mut thread) = working(&pool).await;
    let (mut son, mut grandson) = (child(CHILD), child(GRANDCHILD));

    node.says(&mut thread, "working", &starts(CHILD)).await;
    turn(&node, &mut thread, "A child works on it.").await;
    assert_eq!(scene.round(204).await.ended, 0, "the hub has no child yet");

    let begun = [prompt(), state("working")];
    node.says(&mut son, "working", &begun).await;
    node.says(&mut son, "working", &starts(GRANDCHILD)).await;
    assert_eq!(scene.round(205).await.ended, 0, "the child works");

    node.says(&mut grandson, "working", &begun).await;
    turn(&node, &mut son, "A child of mine works on it.").await;
    assert_eq!(scene.round(206).await.ended, 0, "no turn took the report");
    turn(&node, &mut thread, "Not yet.").await;
    assert_eq!(scene.round(207).await.ended, 0, "the grandchild works");

    turn(&node, &mut grandson, "Done.").await;
    turn(&node, &mut son, "Done.").await;
    turn(&node, &mut thread, DONE).await;
    assert_eq!(scene.round(208).await.ended, 1);
    assert_eq!(scene.github.replies(), [(3, DONE.to_owned())]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_265_a_start_that_the_runner_refused_and_a_child_that_stopped_hold_no_run(
    pool: PgPool,
) {
    let (scene, node, _, mut thread) = working(&pool).await;
    let mut son = child(CHILD);

    node.says(&mut thread, "working", &refused_start()).await;
    node.says(&mut thread, "working", &starts(CHILD)).await;
    turn(&node, &mut thread, DONE).await;
    node.hub.clock.advance(TimeDelta::seconds(1));
    node.says(&mut son, "stopped", &[state("stopped")]).await;

    assert_eq!(scene.round(204).await.ended, 1);
    assert_eq!(scene.github.replies(), [(3, DONE.to_owned())]);
}
