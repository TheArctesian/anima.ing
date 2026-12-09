//! K12 Sections 7.3 and 7.4 for a session (TH210, R-NEW-hubsessions): the run of kind `session`
//! keeps its program after the first turn, sends its offer, takes a prompt of a person in a
//! `command` and answers `commandResult`, and ends with the cause `operator` at a stop of its
//! process. A run of a bot takes no command of a person (THR-275). The program is a script that
//! plays Claude Code.

use std::{path::Path, time::Duration};

use anima_runner_channel::message::{Code, from_runner::FromRunner};
use serde_json::{Value, json};

use super::drive::{claude, install};
use crate::given::{self, RESTRICTED, RUN};

const PROMPTED: &str = "0190a000-0000-7000-8000-0000000000c1";
const STOPPED: &str = "0190a000-0000-7000-8000-0000000000c2";
const NEXT: &str = "zq-second-prompt";

/// A Claude Code that ends its first turn, writes the next line that it hears to `heard`, ends
/// that turn too, and then waits until its input closes.
fn session_claude(heard: &Path) -> String {
    let heard = heard.display();
    let result = r#"echo '{"type":"result","subtype":"success","is_error":false,"result":"done","session_id":"s"}'"#;
    format!(
        "#!/bin/sh\nread -r first\nread -r second\n\
         echo '{{\"type\":\"system\",\"subtype\":\"init\",\"session_id\":\"s\",\"model\":\"m\"}}'\n\
         {result}\nread -r third\nprintf '%s\\n' \"$third\" > {heard}\n{result}\ncat > /dev/null\n"
    )
}

fn runner_of(script: &str, programs: &Path) -> given::Runner {
    let catalogue = install(programs, script, None);
    let programs = programs.to_path_buf();
    given::runner_with(
        move |mut parts| {
            parts.programs = programs;
            given::vendor(catalogue)(parts)
        },
        RESTRICTED,
    )
}

fn start(kind: &str) -> Value {
    let mut start = given::start(RUN);
    start["program"] = json!("claude_code");
    start["kind"] = json!(kind);
    start
}

fn command(id: &str, payload: &Value) -> Value {
    json!({"type": "command", "run": RUN, "id": id, "payload": payload})
}

/// The frames up to the first offer that takes a prompt.
async fn idle_offer(runner: &mut given::Runner) -> Value {
    loop {
        if let FromRunner::Offer(offer) = runner.next_frame().await
            && offer.offer["actions"]
                .as_array()
                .is_some_and(|actions| actions.contains(&json!("prompt")))
        {
            return offer.offer;
        }
    }
}

/// The `commandResult` of `id`, past each other frame: its outcome and its cause.
async fn result_of(runner: &mut given::Runner, id: &str) -> (String, Option<String>) {
    loop {
        if let FromRunner::CommandResult(result) = runner.next_frame().await
            && result.id.to_string() == id
        {
            let cause = result.cause.map(|cause| cause.as_str().to_owned());
            return (result.outcome.as_str().to_owned(), cause);
        }
    }
}

#[tokio::test]
async fn th210_a_session_takes_a_prompt_after_its_turn_and_ends_at_a_stop_of_its_process() {
    given::clear_inheritable();
    let heard = tempfile::NamedTempFile::new().expect("a file");
    let programs = tempfile::tempdir().expect("a folder");
    let mut runner = runner_of(&session_claude(heard.path()), programs.path());
    runner.next().await;
    runner.send(&start("session")).await;
    let offer = idle_offer(&mut runner).await;
    assert_eq!(offer["revision"], 2, "the first offer, then the idle one");
    assert_eq!(offer["requests"], json!([]));

    runner
        .send(&command(
            PROMPTED,
            &json!({"kind": "prompt", "prompt": NEXT}),
        ))
        .await;
    assert_eq!(
        result_of(&mut runner, PROMPTED).await,
        ("recorded".to_owned(), None)
    );
    let mut said = String::new();
    for _ in 0..100 {
        said = std::fs::read_to_string(heard.path()).unwrap_or_default();
        if said.contains(NEXT) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(
        said.contains(NEXT),
        "the prompt of the person reached the program: {said}"
    );

    let process = offer["process"].clone();
    let stop = json!({"kind": "stop", "target": {"kind": "end", "process": process}});
    idle_offer(&mut runner).await;
    runner.send(&command(STOPPED, &stop)).await;
    assert_eq!(
        result_of(&mut runner, STOPPED).await,
        ("recorded".to_owned(), None)
    );
    loop {
        if let FromRunner::Ended(ended) = runner.next_frame().await {
            assert_eq!(ended.result.outcome.as_str(), "stopped");
            assert_eq!(
                ended.result.cause.as_ref().map(Code::as_str),
                Some("operator")
            );
            break;
        }
    }
}

#[tokio::test]
async fn thr_275_a_run_of_a_bot_refuses_a_command_of_a_person() {
    given::clear_inheritable();
    let heard = tempfile::NamedTempFile::new().expect("a file");
    let programs = tempfile::tempdir().expect("a folder");
    let mut runner = runner_of(&claude(heard.path(), true), programs.path());
    runner.next().await;
    runner.send(&start("bot_run")).await;
    runner
        .send(&command(
            PROMPTED,
            &json!({"kind": "prompt", "prompt": NEXT}),
        ))
        .await;
    assert_eq!(
        result_of(&mut runner, PROMPTED).await,
        ("refused".to_owned(), Some("no_process".to_owned()))
    );
}
