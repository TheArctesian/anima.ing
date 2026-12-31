//! What the end of a tree reaches, with a holder that is a socket of the test.

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt as _;
use std::time::Duration;

use agent_threads::{
    control::{Guidance, RunState},
    drive::Program,
};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, BufReader};
use tokio::net::{UnixListener, UnixStream};

use super::super::limits::WaitingStart;
use super::*;
use crate::threads::runner::{serving, tests::row, thread::Thread};
use crate::threads::{holder, link::HolderLink};

#[tokio::test]
async fn wks_058_only_the_word_of_the_holder_says_that_a_thread_ended() {
    for (outcome, said) in [
        (Outcome::Stopped { all_ended: true }, true),
        (Outcome::Stopped { all_ended: false }, false),
        (
            Outcome::Refused {
                why: Refusal::NotRunning,
            },
            true,
        ),
        (
            Outcome::Refused {
                why: Refusal::Holder,
            },
            false,
        ),
    ] {
        let (caller, frames) = socket::internal_caller();
        caller.answer(outcome);
        assert_eq!(ended(frames).await, said);
    }
    let (caller, frames) = socket::internal_caller();
    drop(caller);
    assert!(!ended(frames).await);
}

const ROOT: Uuid = Uuid::from_u128(1);
const CHILD: Uuid = Uuid::from_u128(2);
const GRANDCHILD: Uuid = Uuid::from_u128(3);
const OTHER: Uuid = Uuid::from_u128(4);
const CHILD_OF_OTHER: Uuid = Uuid::from_u128(5);

/// A runner with two trees, and the threads that `root` stops at the holder with its tree.
async fn stopped_with(root: RunState) -> (BTreeSet<Uuid>, Vec<Uuid>) {
    let temp = tempfile::tempdir_in("/tmp").expect("a folder");
    let dir = crate::threads::link::folder(temp.path());
    std::fs::create_dir_all(&dir).expect("the folder of the threads");
    let private = |path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("private");
    };
    private(dir.as_path(), 0o700);
    let socket = dir.join(holder::SOCKET);
    let listener = UnixListener::bind(&socket).expect("the socket of the holder");
    private(socket.as_path(), 0o600);
    let link = HolderLink::connect(&dir).await.expect("a link");
    let (peer, _) = listener.accept().await.expect("the runner");
    let mut runner = serving::tests::fixture(&dir, link);
    for (id, parent, state) in [
        (ROOT, None, root),
        (CHILD, Some(ROOT), RunState::Working),
        (GRANDCHILD, Some(CHILD), RunState::Idle),
        (OTHER, None, RunState::Working),
        (CHILD_OF_OTHER, Some(OTHER), RunState::Working),
    ] {
        let mut row = row(Program::ClaudeCode);
        (row.id, row.parent, row.state) = (id, parent, state);
        runner.threads.insert(id, Thread::new(row, None, None));
    }
    for parent in [GRANDCHILD, CHILD_OF_OTHER] {
        runner.tree.saved.waiting.push(WaitingStart {
            id: Uuid::now_v7(),
            parent,
            limit: Guidance::Children,
            call: json!({}),
            asked: chrono::Utc::now(),
        });
    }
    let (caller, _frames) = socket::internal_caller();
    runner.stop_tree(ROOT, caller).await;
    let waiting = runner.tree.saved.waiting.iter();
    let waiting = waiting.map(|start| start.parent).collect();
    drop(runner);
    (stops(peer).await, waiting)
}

/// The threads that the holder is asked to stop, until the runner goes away.
async fn stops(peer: UnixStream) -> BTreeSet<Uuid> {
    let mut lines = BufReader::new(peer).lines();
    let mut stopped = BTreeSet::new();
    let read = async {
        while let Ok(Some(line)) = lines.next_line().await {
            let frame: Value = serde_json::from_str(&line).expect("a frame");
            if frame["do"] == "stop" {
                stopped.insert(serde_json::from_value(frame["thread"].clone()).expect("an ID"));
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(10), read)
        .await
        .expect("the runner closes its link");
    stopped
}

#[tokio::test]
async fn wks_058_the_stop_reaches_the_whole_tree_and_no_other() {
    let (stopped, waiting) = stopped_with(RunState::Working).await;
    assert_eq!(stopped, BTreeSet::from([ROOT, CHILD, GRANDCHILD]));
    assert_eq!(waiting, [CHILD_OF_OTHER], "a start of the tree is dropped");
}

#[tokio::test]
async fn wks_058_the_threads_below_an_agent_that_ended_first_end_too() {
    let (stopped, _) = stopped_with(RunState::Stopped).await;
    assert_eq!(stopped, BTreeSet::from([CHILD, GRANDCHILD]));
}
