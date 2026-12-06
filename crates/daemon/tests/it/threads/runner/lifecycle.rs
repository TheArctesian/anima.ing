use agent_threads::control::{Action, Change, CommandReceipt, CommandResult, Outcome, RunState};
use agent_threads::drive::{Answer, Mode, Program};
use uuid::Uuid;

use super::super::gone;
use super::{Kit, change, child_pid, state_is};

/// Starts a thread, answers its request, and waits for its turn to end: the thread, the request
/// and the child that the made program left.
async fn start_and_answer(kit: &Kit) -> (Uuid, Uuid, u32) {
    let mut client = kit.client().await;
    let watch = client.call(Action::Watch).await;
    assert_eq!(client.done(watch).await, Outcome::Ok);
    let start = client
        .call(Action::Start {
            provider_address: None,
            program: Program::ClaudeCode,
            folder: kit.path("work"),
            mode: Mode::FullAccess,
            model: None,
            effort: None,
            speed: None,
            prompt: "Run the command".to_owned(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: false,
            base: None,
        })
        .await;
    let Outcome::Started { thread, .. } = client.done(start).await else {
        panic!("the thread started");
    };
    let asked = client
        .until(|reply| matches!(change(reply), Some(Change::Asked { .. })))
        .await;
    let Some(Change::Asked { request, detail }) = change(&asked) else {
        unreachable!()
    };
    assert_eq!(detail.subject, "sleep 300");
    let request: Uuid = *request;
    client.until(state_is(RunState::NeedsYou)).await;
    let answer = client
        .call(Action::Answer {
            thread,
            request,
            answer: Answer::Allow,
        })
        .await;
    assert_eq!(client.done(answer).await, Outcome::Ok);
    client.until(state_is(RunState::Idle)).await;
    let child = child_pid(&kit.path("work")).await;

    (thread, request, child)
}

#[tokio::test]
async fn th11_a_thread_starts_asks_is_answered_survives_a_restart_and_stops_with_its_children() {
    let mut kit = Kit::new();
    let (thread, request, child) = start_and_answer(&kit).await;

    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    let list = client.call(Action::List).await;
    let Outcome::Threads { threads, .. } = client.done(list).await else {
        panic!("threads")
    };
    assert_eq!(threads.len(), 1);
    assert_eq!(
        threads[0].state,
        RunState::Idle,
        "the program stayed in the holder"
    );
    assert_eq!(
        threads[0].session.as_deref(),
        Some(thread.to_string().as_str())
    );
    let again = client
        .call(Action::Answer {
            thread,
            request,
            answer: Answer::Allow,
        })
        .await;
    assert!(
        matches!(client.done(again).await, Outcome::Refused { .. }),
        "one answer for each request"
    );

    let stop = client.call(Action::Stop { thread }).await;
    assert_eq!(
        client.done(stop).await,
        Outcome::Stopped { all_ended: true }
    );
    assert!(
        gone(child).await,
        "the child in its own group ended with the program"
    );
    let log = std::fs::read_to_string(kit.threads().join("runner.log")).expect("a log");
    assert!(!log.contains("Run the command"), "the log holds no prompt");
    for kind in ["start", "answer", "stop", "refusal"] {
        assert!(
            log.contains(&format!(r#""kind":"{kind}""#)),
            "{kind} in {log}"
        );
    }
}

const RECEIPTS: &str = r#"#!/usr/bin/perl
$| = 1;
my $sid = "none";
for my $i (0 .. $#ARGV) { $sid = $ARGV[$i + 1] if $ARGV[$i] eq "--session-id"; }
print qq({"type":"system","subtype":"init","session_id":"$sid","model":"made","permissionMode":"default"}\n);
while (<STDIN>) {
    next unless /"type":"user"/;
    print qq({"type":"assistant","message":{"content":[{"type":"tool_use","id":"build-id","name":"Bash","input":{"command":"build fixture-argument"}},{"type":"tool_use","id":"test-id","name":"Bash","input":{"command":"test fixture-argument"}},{"type":"tool_use","id":"review-id","name":"Bash","input":{"command":"review fixture-argument"}}]}}\n);
    print qq({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"build-id","content":""},{"type":"tool_result","tool_use_id":"test-id","content":"fixture-log","is_error":true},{"type":"tool_result","tool_use_id":"not-observed","content":"unbound"}]}}\n);
    print qq({"type":"result","subtype":"success","is_error":false,"result":"","terminal_reason":"completed"}\n);
}
"#;

async fn start_receipts(kit: &Kit) -> (Uuid, super::Client) {
    let mut client = kit.client().await;
    let watch = client.call(Action::Watch).await;
    assert_eq!(client.done(watch).await, Outcome::Ok);
    let start = client
        .call(Action::Start {
            provider_address: None,
            program: Program::ClaudeCode,
            folder: kit.path("work"),
            mode: Mode::Ask,
            model: None,
            effort: None,
            speed: None,
            prompt: "fixture-prompt".to_owned(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: false,
            base: None,
        })
        .await;
    let Outcome::Started { thread, .. } = client.done(start).await else {
        panic!("fixture thread did not start");
    };
    client.until(state_is(RunState::Idle)).await;
    (thread, client)
}

fn assert_private_evidence(kit: &Kit, receipts: &[CommandReceipt]) {
    assert_eq!(
        receipts
            .iter()
            .map(|entry| entry.result)
            .collect::<Vec<_>>(),
        [
            CommandResult::ReportedSuccess,
            CommandResult::ReportedFailure,
            CommandResult::EffectsUnconfirmed,
        ],
    );
    assert!(receipts.iter().all(|entry| entry.turn == receipts[0].turn));
    assert!(
        receipts
            .windows(2)
            .all(|pair| pair[0].attempt < pair[1].attempt)
    );
    let record = std::fs::read(kit.threads().join("threads.json")).expect("runner record");
    let record: serde_json::Value = serde_json::from_slice(&record).expect("JSON runner record");
    let evidence = &record["threads"][0]["execution"];
    assert!(evidence.is_object(), "the attempt evidence was retained");
    let evidence = evidence.to_string();
    for sensitive in [
        "fixture-argument",
        "fixture-log",
        "fixture-prompt",
        "review-id",
    ] {
        assert!(
            !evidence.contains(sensitive),
            "command evidence exposed {sensitive}"
        );
    }
}

#[tokio::test]
async fn th152_keeps_the_reported_results_and_uncertain_effects_after_a_runner_crash() {
    let mut kit = Kit::with(RECEIPTS);
    let (thread, mut client) = start_receipts(&kit).await;
    let read = Action::ExecutionReceipts { thread };
    let id = client.call(read.clone()).await;
    let Outcome::ExecutionReceipts { receipts, .. } = client.done(id).await else {
        panic!("missing execution receipts");
    };
    assert_private_evidence(&kit, &receipts);

    // A crash skips the normal final save. The holder and its provider stay up.
    let mut runner = kit.runner.take().expect("fixture runner");
    runner.kill().expect("crash fixture runner");
    runner.wait().expect("reap fixture runner");
    kit.start();
    let mut client = kit.client().await;
    let version = client.call(Action::Version).await;
    assert!(matches!(
        client.done(version).await,
        Outcome::Version {
            execution_receipts: true,
            ..
        }
    ));
    let id = client.call(read).await;
    assert_eq!(
        client.done(id).await,
        Outcome::ExecutionReceipts { thread, receipts }
    );
    let wrong = client
        .call(Action::ExecutionReceipts {
            thread: Uuid::nil(),
        })
        .await;
    assert_eq!(
        client.done(wrong).await,
        Outcome::Refused {
            why: agent_threads::control::Refusal::UnknownThread
        },
    );
}
