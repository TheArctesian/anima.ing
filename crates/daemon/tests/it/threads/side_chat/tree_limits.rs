//! TH83 through the real runner, holder and stdio adapter: a start of an agent past a soft
//! limit waits for the person, its tree goes to "Needs you" naming the limit, and only the
//! answer of the person lets it start or drops it (THR-071, THR-114).

use agent_threads::control::{Action, Guidance, Limits, Outcome};
use serde_json::{Value, json};
use uuid::Uuid;

use super::tree_messages::{START, answer, idle, rows, until};
use super::tree_tools::credential;
use super::{Client, Kit, call, kit, parent, wire};

/// The parent of a tree with five children, the most of the first guidance, each idle.
async fn five_children(
    kit: &Kit,
    calls: &mut Client,
    watch: &mut Client,
) -> (Uuid, std::path::PathBuf) {
    let one = parent(kit, calls, watch).await;
    let one_file = credential(&wire(&kit.path("work"), "thread/start")[0]);
    for _ in 0..5 {
        let started = answer(&one_file, START, &brief(kit)).expect("within the guidance");
        let child: Uuid = serde_json::from_value(started["thread"].clone()).expect("an ID");
        idle(calls, child).await;
    }
    (one, one_file)
}

fn brief(kit: &Kit) -> Value {
    json!({"brief": "child brief", "program": "codex", "place": "folder", "folder": kit.path("work")})
}

async fn children_of(calls: &mut Client, parent: Uuid) -> usize {
    rows(calls)
        .await
        .iter()
        .filter(|row| row.parent == Some(parent))
        .count()
}

#[tokio::test]
async fn th83_a_start_past_the_guidance_waits_until_the_person_says_yes() {
    let kit = kit();
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    let (one, one_file) = five_children(&kit, &mut calls, &mut watch).await;

    let waits = answer(&one_file, START, &brief(&kit)).expect("an answer, not a refusal");
    assert_eq!(waits["state"], "waits_for_the_person");
    assert_eq!(waits["limit"], "children");
    assert!(
        waits["words"]
            .as_str()
            .is_some_and(|words| words.starts_with("Wait for the person"))
    );
    let rows = rows(&mut calls).await;
    let root = rows.iter().find(|row| row.id == one).expect("the root");
    assert_eq!(root.tree_limit, Some(Guidance::Children));
    let held = root.tree_held.as_deref().unwrap_or_default();
    assert!(
        held.contains("more than 5 children of one thread"),
        "{held}"
    );
    assert!(held.contains("cyberpsychosis"), "{held}");
    assert_eq!(children_of(&mut calls, one).await, 5, "nothing started");
    let listed = answer(&one_file, "anima_thread_children", &json!({})).expect("a list");
    assert_eq!(listed["starts_waiting"][0]["limit"], "children");
    // A second start of the agent while its tree waits is refused, and starts nothing.
    let again = answer(&one_file, START, &brief(&kit)).expect_err("the tree waits");
    assert!(
        again.starts_with("This tree waits for the person"),
        "{again}"
    );
    // The release of a rate does not answer the question of a limit.
    call(&mut calls, Action::ReleaseTree { thread: one }).await;
    let rows = self::rows(&mut calls).await;
    assert!(
        rows.iter()
            .any(|row| row.id == one && row.tree_limit.is_some())
    );

    let raised = call(
        &mut calls,
        Action::AnswerLimit {
            thread: one,
            raise: true,
        },
    )
    .await;
    assert_eq!(
        raised,
        Outcome::Limits {
            limits: Limits::FIRST.raised()
        }
    );
    until("the child that waited starts", async || {
        children_of(&mut calls, one).await == 6
    })
    .await;
    let rows = self::rows(&mut calls).await;
    assert!(
        rows.iter()
            .all(|row| row.tree_held.is_none() && row.tree_limit.is_none())
    );
}

#[tokio::test]
async fn th83_a_no_keeps_the_limit_and_drops_the_start_that_waited() {
    let kit = kit();
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    let (one, one_file) = five_children(&kit, &mut calls, &mut watch).await;
    let waits = answer(&one_file, START, &brief(&kit)).expect("an answer");
    assert_eq!(waits["state"], "waits_for_the_person");

    let kept = call(
        &mut calls,
        Action::AnswerLimit {
            thread: one,
            raise: false,
        },
    )
    .await;
    assert_eq!(
        kept,
        Outcome::Limits {
            limits: Limits::FIRST
        }
    );
    let rows = rows(&mut calls).await;
    assert!(rows.iter().all(|row| row.tree_held.is_none()));
    assert_eq!(children_of(&mut calls, one).await, 5);
    let listed = answer(&one_file, "anima_thread_children", &json!({})).expect("a list");
    assert!(listed.get("starts_waiting").is_none());
    // The guidance holds: the next start waits again.
    let next = answer(&one_file, START, &brief(&kit)).expect("an answer");
    assert_eq!(next["state"], "waits_for_the_person");
}

/// No tool of a tree raises a limit; the calls of the person that do are refused from a
/// process of an agent by `for_the_person` (its unit test in `calls/permissions.rs`).
#[tokio::test]
async fn th83_no_tool_of_a_tree_raises_a_limit() {
    let kit = kit();
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    parent(&kit, &mut calls, &mut watch).await;
    let one_file = credential(&wire(&kit.path("work"), "thread/start")[0]);
    let listed = super::tree_tools::tool(&one_file, "anima_thread_children", &json!({}));
    let tools = listed[1]["result"]["tools"].to_string();
    for word in ["limit", "raise", "approve"] {
        assert!(!tools.contains(&format!("anima_thread_{word}")), "{tools}");
    }
}
