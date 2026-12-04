use std::path::{Path, PathBuf};

use agent_threads::control::{Action, Outcome, RunState};
use agent_threads::drive::{Mode, Program};
use agent_threads::git::Scope;
use agent_threads::git::workspace::{Outcome as Read, Refusal, Request};
use uuid::Uuid;

use super::{CLAUDE_TURNS, Client, Kit, git, one_commit, state_is, turns_of};

pub(super) async fn start(client: &mut Client, folder: &Path, worktree: bool) -> (Uuid, PathBuf) {
    let asked = client
        .call(Action::Start {
            provider_address: None,
            program: Program::ClaudeCode,
            folder: folder.to_owned(),
            mode: Mode::Ask,
            model: None,
            effort: None,
            speed: None,
            prompt: "Change it".to_owned(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree,
            base: None,
        })
        .await;
    let answer = client.done(asked).await;
    let Outcome::Started { thread, folder } = answer else {
        panic!("thread starts: {answer:?}");
    };
    client.until(state_is(RunState::Idle)).await;
    (thread, folder)
}

async fn changes(client: &mut Client, thread: Uuid, scope: Scope) -> Read {
    let asked = client
        .call(Action::WorkspaceChanges(Request { thread, scope }))
        .await;
    let answer = client.done(asked).await;
    let Outcome::WorkspaceChanges { result } = answer else {
        panic!("runner answers the workspace read: {answer:?}");
    };
    result
}

#[tokio::test]
async fn changes_follow_the_stored_thread_to_its_registered_worktree() {
    let kit = Kit::with(CLAUDE_TURNS);
    let checkout = kit.path("work");
    one_commit(&checkout);
    let mut client = kit.client().await;
    let watch = client.call(Action::Watch).await;
    client.done(watch).await;

    let (registered, folder) = start(&mut client, &checkout, true).await;
    assert_eq!(turns_of(&mut client, registered).await, [0, 1]);
    std::fs::write(folder.join("a"), "registered worktree edit\n").expect("write fixture patch");
    let Read::Ready {
        turns,
        changes: shown,
    } = changes(&mut client, registered, Scope::Uncommitted).await
    else {
        panic!("read the registered worktree");
    };
    assert_eq!(turns, [1]);
    assert_eq!(shown.files.len(), 1);
    assert_eq!(shown.files[0].path, "a");
    assert!(
        shown.files[0]
            .patch
            .as_ref()
            .is_some_and(|patch| patch.contains("+registered worktree edit"))
    );
    assert_eq!(shown.snapshot, None);
    assert_eq!(
        std::fs::read_to_string(checkout.join("a")).expect("original checkout"),
        "a"
    );
    assert!(
        matches!(changes(&mut client, registered, Scope::Turn { turn: 1 }).await,
        Read::Ready { changes, .. } if changes.files.is_empty())
    );

    std::fs::write(folder.join("a"), "m\n".repeat(1_600)).expect("write small multi-line patch");
    assert!(matches!(
        changes(&mut client, registered, Scope::Uncommitted).await,
        Read::Ready { changes, .. } if changes.truncated
            && changes.additions == 1_600 && changes.files[0].patch.is_none()
    ));

    let linked = checkout.with_file_name("unregistered");
    git(
        &checkout,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            linked.to_str().expect("fixture path"),
        ],
    );
    let (unregistered, _) = start(&mut client, &linked, false).await;
    assert_eq!(
        changes(&mut client, unregistered, Scope::Uncommitted).await,
        Read::Refused {
            why: Refusal::NoWorktree
        }
    );
}
