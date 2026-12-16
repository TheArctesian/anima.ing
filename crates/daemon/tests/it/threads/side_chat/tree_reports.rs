//! TH84 through the real runner, holder and stdio adapter: each turn of a child ends with one
//! report to its parent, known by the child and its completed turn across an interrupted
//! delivery and a restart, and a "done" that the runner checks (THR-068, THR-200 to THR-202).

use std::time::Duration;

use agent_threads::control::{Action, Outcome};
use agent_threads::tree::{Delivery, Letter, LetterKind};
use serde_json::json;
use uuid::Uuid;

use super::tree_messages::{START, answer, child, idle, letters, until};
use super::tree_tools::credential;
use super::{Client, Kit, call, kit, parent, send, wire};

/// The reports from `child`, as (turn, state, line of the runner, text).
fn reports(letters: &[Letter], child: Uuid) -> Vec<(u64, Delivery, String, String)> {
    letters
        .iter()
        .filter(|letter| {
            letter.envelope.kind == LetterKind::Report && letter.envelope.from == child
        })
        .map(|letter| {
            let envelope = &letter.envelope;
            let checked = envelope.checked.clone().unwrap_or_default();
            (envelope.turn, letter.state, checked, envelope.text.clone())
        })
        .collect()
}

async fn reports_of(calls: &mut Client, child: Uuid) -> Vec<(u64, Delivery, String, String)> {
    reports(&letters(calls, child).await, child)
}

/// The acceptance note of TH84 (Section 6.8): two successive reports, the delivery of one held
/// while its parent is stopped and the runner restarts, a sibling with a turn of the same
/// number, and a turn after the restart that keeps its own number.
#[tokio::test]
async fn th84_a_report_is_known_by_its_child_and_turn_across_a_held_delivery_and_a_restart() {
    let mut kit = kit();
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    let one = parent(&kit, &mut calls, &mut watch).await;
    let folder = kit.path("work");
    let one_file = credential(&wire(&folder, "thread/start")[0]);
    let (first, _) = child(&kit, &mut calls, (one, &one_file)).await;
    let (sibling, _) = child(&kit, &mut calls, (one, &one_file)).await;
    until("the report of the first turn of each child", async || {
        let tree = letters(&mut calls, one).await;
        reports(&tree, first)
            .first()
            .is_some_and(|report| report.1 == Delivery::Delivered)
            && reports(&tree, sibling).len() == 1
    })
    .await;

    assert_eq!(
        call(&mut calls, Action::Stop { thread: one }).await,
        Outcome::Stopped { all_ended: true }
    );
    assert_eq!(call(&mut calls, send(first, "go on")).await, Outcome::Ok);
    until(
        "the second report waits for the stopped parent",
        async || {
            reports_of(&mut calls, first)
                .await
                .iter()
                .any(|(turn, state, ..)| *turn == 2 && *state == Delivery::Held)
        },
    )
    .await;

    let (mut restarted, shown) = third_turn_after_a_restart(&mut kit, first).await;
    let turns: Vec<u64> = shown.iter().map(|(turn, ..)| *turn).collect();
    assert_eq!(
        turns,
        [1, 2, 3],
        "one report for each turn, never a number again"
    );
    let states: Vec<_> = shown.iter().map(|(_, state, ..)| *state).collect();
    assert_eq!(
        states,
        [Delivery::Delivered, Delivery::Held, Delivery::Held],
        "the stopped parent holds both later reports in order"
    );
    for (turn, _, checked, _) in &shown {
        assert!(
            checked.starts_with(&format!("report of turn {turn}: not done")),
            "{checked}"
        );
    }
    let of_sibling = reports_of(&mut restarted, sibling).await;
    assert_eq!(of_sibling.len(), 1, "a sibling's report stays its own");
}

/// Restarts the runner, then gives `first` a third turn: the client and its reports.
async fn third_turn_after_a_restart(
    kit: &mut Kit,
    first: Uuid,
) -> (Client, Vec<(u64, Delivery, String, String)>) {
    kit.end_runner();
    kit.start();
    let mut restarted = kit.client().await;
    assert_eq!(call(&mut restarted, Action::Watch).await, Outcome::Ok);
    tokio::time::sleep(Duration::from_millis(300)).await;
    idle(&mut restarted, first).await;
    assert_eq!(
        call(&mut restarted, send(first, "and again")).await,
        Outcome::Ok
    );
    until(
        "the turn after the restart reports with its own number",
        async || reports_of(&mut restarted, first).await.len() == 3,
    )
    .await;
    let shown = reports_of(&mut restarted, first).await;
    (restarted, shown)
}

/// A child of `one` whose brief names a file check and the approval of the person, and
/// whose every turn ends with a report in the form that claims done.
fn child_with_checks(folder: &std::path::Path, one_file: &std::path::Path) -> Uuid {
    std::fs::write(
        folder.join("say-report"),
        "Wrote it.\nNow true: proof.txt says hello\nNot done or not verified: none\nBranch or pull request: none\n",
    )
    .expect("the reply of the synthetic program");
    std::fs::write(folder.join("proof.txt"), "hello proof").expect("the file of the check");
    let checks = json!([
        {"check": "file_holds", "path": "proof.txt", "text": "hello"},
        {"check": "person_approved"},
    ]);
    let started = answer(
        one_file,
        START,
        &json!({"brief": "write the proof", "program": "codex", "place": "folder", "folder": folder, "done": checks}),
    )
    .expect("a child with checks of done");
    serde_json::from_value(started["thread"].clone()).expect("an ID")
}

#[tokio::test]
async fn th84_done_is_checked_only_when_each_check_of_the_brief_passes() {
    let kit = kit();
    let folder = kit.path("work");
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    let one = parent(&kit, &mut calls, &mut watch).await;
    let one_file = credential(&wire(&folder, "thread/start")[0]);
    let child = child_with_checks(&folder, &one_file);
    until("the brief ends with the form and the checks", async || {
        wire(&folder, "turn/start").iter().any(|start| {
            let text = start.to_string();
            text.contains("write the proof")
                && text.contains("Not done or not verified")
                && text.contains("a person approved")
        })
    })
    .await;

    until("the report of the first turn", async || {
        !reports_of(&mut calls, child).await.is_empty()
    })
    .await;
    let first = reports_of(&mut calls, child).await;
    let (_, _, checked, text) = &first[0];
    assert!(
        checked.starts_with("report of turn 1: done (claimed)"),
        "{checked}"
    );
    assert!(checked.contains("a person approved: failed"), "{checked}");
    assert!(
        !checked.contains("proof.txt"),
        "the file check passed: {checked}"
    );
    assert!(text.starts_with("Now true: proof.txt says hello"), "{text}");

    idle(&mut calls, child).await;
    assert_eq!(
        call(&mut calls, Action::ApproveDone { thread: child }).await,
        Outcome::Ok
    );
    assert_eq!(
        call(&mut calls, send(child, "check again")).await,
        Outcome::Ok
    );
    until("the report of the second turn", async || {
        reports_of(&mut calls, child).await.len() == 2
    })
    .await;
    let second = reports_of(&mut calls, child).await;
    assert_eq!(
        second[1].2,
        "report of turn 2: done (checked): proof.txt holds the given text; a person approved"
    );
    // The person approves only children.
    assert!(matches!(
        call(&mut calls, Action::ApproveDone { thread: one }).await,
        Outcome::Refused { .. }
    ));
}
