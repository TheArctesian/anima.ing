use std::path::{Path, PathBuf};

use agent_threads::control::{Action, Outcome, RunState};
use agent_threads::drive::{Mode, Program};
use agent_threads::git::Scope;
use agent_threads::git::workspace::{
    Outcome as Read, Refusal, Request, ViewRequest, ViewScope, ViewState, Viewable,
};
use uuid::Uuid;

use super::{CLAUDE_TURNS, Client, Kit, git, one_commit, state_is, turns_of};

mod review_comments;
mod turn_review;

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
            profile: None,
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
    read_changes(
        client,
        Request {
            thread,
            scope,
            turn_end: None,
        },
    )
    .await
}

async fn read_changes(client: &mut Client, request: Request) -> Read {
    let asked = client.call(Action::WorkspaceChanges(request)).await;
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
        viewed,
        ..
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
    assert_eq!((shown.snapshot, viewed), (None, Vec::<Viewable>::new()));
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

async fn finish_checkpoint(client: &mut Client, thread: Uuid, turn: u32) {
    let asked = client
        .call(Action::Send {
            thread,
            text: "Capture the next checkpoint".to_owned(),
            attachments: Vec::new(),
            skills: Vec::new(),
        })
        .await;
    assert_eq!(client.done(asked).await, Outcome::Ok);
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        loop {
            if matches!(
                changes(client, thread, Scope::Turn { turn }).await,
                Read::Ready { .. }
            ) {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(30)).await;
        }
    })
    .await
    .expect("checkpoint available");
}

async fn viewable(client: &mut Client, thread: Uuid, scope: Scope) -> Viewable {
    let Read::Ready { mut viewed, .. } = changes(client, thread, scope).await else {
        panic!("read the checkpoint diff");
    };
    assert_eq!(viewed.len(), 1);
    viewed.pop().expect("viewable fixture file")
}

async fn view(client: &mut Client, request: ViewRequest) -> Outcome {
    let sent = client.call(Action::WorkspaceViewed(request)).await;
    client.done(sent).await
}

async fn accept_first_view(client: &mut Client, thread: Uuid) -> ViewRequest {
    let first = viewable(client, thread, Scope::Thread).await;
    assert_eq!(first.state, ViewState::Unviewed);
    let request = ViewRequest {
        thread,
        scope: ViewScope::Thread,
        path: first.path,
        proof: first.proof,
        viewed: true,
    };
    assert!(matches!(
        view(
            client,
            ViewRequest {
                scope: ViewScope::Turn { turn: 2 },
                ..request.clone()
            }
        )
        .await,
        Outcome::Refused { .. }
    ));
    assert!(matches!(
        view(
            client,
            ViewRequest {
                path: "another".into(),
                ..request.clone()
            }
        )
        .await,
        Outcome::Refused { .. }
    ));
    assert_eq!(view(client, request.clone()).await, Outcome::Ok);
    assert_eq!(
        viewable(client, thread, Scope::Thread).await.state,
        ViewState::Viewed
    );
    assert_eq!(
        viewable(client, thread, Scope::Turn { turn: 2 })
            .await
            .state,
        ViewState::Unviewed
    );
    request
}

async fn clear_after_restart(client: &mut Client, request: ViewRequest) {
    let changed = viewable(client, request.thread, Scope::Thread).await;
    assert_eq!(changed.state, ViewState::Changed);
    assert!(matches!(
        view(client, request.clone()).await,
        Outcome::Refused { .. }
    ));
    let thread = request.thread;
    let next = ViewRequest {
        proof: changed.proof,
        ..request
    };
    assert_eq!(view(client, next.clone()).await, Outcome::Ok);
    assert_eq!(
        viewable(client, thread, Scope::Thread).await.state,
        ViewState::Viewed
    );
    assert_eq!(
        view(
            client,
            ViewRequest {
                viewed: false,
                ..next
            }
        )
        .await,
        Outcome::Ok
    );
    assert_eq!(
        viewable(client, thread, Scope::Thread).await.state,
        ViewState::Unviewed
    );
}

#[tokio::test]
async fn th43_viewed_keeps_the_exact_accepted_patch_and_scope_across_restart() {
    let mut kit = Kit::with(CLAUDE_TURNS);
    let checkout = kit.path("work");
    one_commit(&checkout);
    let mut client = kit.client().await;
    let watch = client.call(Action::Watch).await;
    client.done(watch).await;
    let (thread, folder) = start(&mut client, &checkout, true).await;
    assert_eq!(turns_of(&mut client, thread).await, [0, 1]);
    std::fs::write(folder.join("a"), "checkpoint once\n").expect("edit worktree");
    finish_checkpoint(&mut client, thread, 2).await;

    let request = accept_first_view(&mut client, thread).await;

    std::fs::write(folder.join("a"), "checkpoint again\n").expect("edit worktree again");
    std::fs::write(folder.join("binary"), b"\0binary\n").expect("binary fixture");
    finish_checkpoint(&mut client, thread, 3).await;
    assert_eq!(
        viewable(&mut client, thread, Scope::Thread).await.state,
        ViewState::Changed
    );
    assert_eq!(
        viewable(&mut client, thread, Scope::Turn { turn: 2 })
            .await
            .state,
        ViewState::Unviewed
    );

    drop(client);
    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    clear_after_restart(&mut client, request).await;

    std::fs::write(folder.join("a"), "m\n".repeat(1600)).expect("over-limit checkpoint patch");
    finish_checkpoint(&mut client, thread, 4).await;
    assert!(matches!(
        changes(&mut client, thread, Scope::Thread).await,
        Read::Ready { changes, viewed, .. } if changes.truncated && viewed.is_empty()
    ));
}
