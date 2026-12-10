//! K12 Section 7.4: a `command` of the kind `git` replaces the token in the home of a living run,
//! through the helper of the real program as the user of its slot.

use std::{sync::Arc, time::Duration};

use anima_runner::{place::GIT_TOKEN_FILE, supervisor::Drive};
use anima_runner_channel::message::{Code, RunState, from_runner::FromRunner};
use async_trait::async_trait;
use serde_json::json;
use tokio::sync::oneshot;

use crate::given::{self, RESTRICTED, RUN};

/// A drive that waits for a stop.
struct Waits;

#[async_trait]
impl Drive for Waits {
    async fn drive(
        &self,
        _: &anima_runner::supervisor::life::Prepared,
        _: &anima_runner_channel::secret::Prompt,
        stopped: oneshot::Receiver<Code>,
    ) -> anima_runner::supervisor::life::Ending {
        let cause = stopped.await.ok();
        anima_runner::supervisor::life::Ending {
            outcome: Code::new("stopped").expect("a code"),
            cause,
        }
    }
}

#[tokio::test]
async fn k12_7_4_a_git_command_replaces_the_token_of_a_living_run() {
    given::clear_inheritable();
    let mut runner = given::runner(Arc::new(Waits), RESTRICTED);
    runner.next().await;
    runner.send(&given::start(RUN)).await;
    for state in [RunState::Preparing, RunState::Running] {
        let FromRunner::State(reported) = runner.next_frame().await else {
            panic!("a state")
        };
        assert_eq!(reported.state, state);
    }
    let id = "0190a000-0000-7000-8000-0000000000c2";
    let git = json!({"kind": "git", "token": "ghs_renewed", "expiresAt": "2026-12-09T13:00:00Z"});
    runner
        .send(&json!({"type": "command", "run": RUN, "id": id, "payload": git}))
        .await;
    let FromRunner::CommandResult(result) = runner.next_frame().await else {
        panic!("a command result")
    };
    assert_eq!((result.outcome.as_str(), result.cause), ("recorded", None));
    let home = std::fs::read_dir(runner.runs())
        .expect("runs")
        .next()
        .expect("one home")
        .expect("an entry")
        .path();
    let mut token = Vec::new();
    for _ in 0..100 {
        token = std::fs::read(home.join(GIT_TOKEN_FILE)).unwrap_or_default();
        if token == b"ghs_renewed" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(token, b"ghs_renewed");
    runner
        .send(&json!({"type": "stop", "run": RUN, "reason": "operator"}))
        .await;
    assert!(matches!(runner.next_frame().await, FromRunner::Ended(_)));
}
