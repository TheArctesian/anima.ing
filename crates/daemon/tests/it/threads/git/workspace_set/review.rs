use agent_threads::control::repositories::{Read, Request, ViewedRequest};
use agent_threads::git::workspace::{
    Outcome as Patch, ViewRequest, ViewScope, ViewState, Viewable,
};
use agent_threads::git::{GitAction, GitOutcome, Scope};

use super::{
    Action, CLAUDE_TURNS, CODEX, Client, Kit, Outcome, Uuid, call, checkpoint, one_commit,
    start_registered,
};

async fn patch(client: &mut Client, thread: Uuid, repository: &str, end: u64) -> Viewable {
    let answer = call(
        client,
        Action::WorkspaceRepository(Request {
            thread,
            read: Read::Changes {
                repository: repository.into(),
                scope: Some(Scope::Thread),
                turn_end: Some(end),
            },
        }),
    )
    .await;
    let Outcome::WorkspaceChanges {
        result:
            Patch::Ready {
                viewed,
                changes,
                checkpoint: Some(checkpoint),
                ..
            },
    } = answer
    else {
        panic!("read the exact repository's second checkpoint: {answer:?}");
    };
    assert_eq!((checkpoint.turn, checkpoint.turn_end), (2, Some(end)));
    let patch = changes
        .files
        .iter()
        .find(|file| file.path == "a")
        .and_then(|file| file.patch.as_ref());
    assert!(patch.is_some_and(|patch| patch.contains("+identical edit")));
    viewed
        .into_iter()
        .find(|file| file.path == "a")
        .expect("matching patch is reviewable")
}

async fn mark(client: &mut Client, repository: &str, view: ViewRequest) -> Outcome {
    call(
        client,
        Action::WorkspaceRepositoryViewed(ViewedRequest {
            repository: repository.into(),
            view,
        }),
    )
    .await
}

async fn checkpoint_matching_patches(kit: &mut Kit) -> (Client, Uuid, u64) {
    std::fs::write(kit.path("bin/codex"), CODEX).expect("fixture provider");
    let (primary, docs) = (kit.path("work"), kit.path("documentation"));
    std::fs::create_dir(&docs).expect("second project");
    one_commit(&primary);
    one_commit(&docs);
    kit.start();
    let mut client = kit.client().await;
    let (thread, folder) = start_registered(&mut client, &primary, &docs).await;
    assert!(checkpoint(&mut client, thread, "work", 1).await);
    assert!(checkpoint(&mut client, thread, "documentation", 1).await);
    for root in [&folder, &folder.with_file_name("documentation")] {
        std::fs::write(root.join("a"), "identical edit\n").expect("matching patches");
    }
    assert_eq!(
        call(
            &mut client,
            Action::Send {
                thread,
                text: "Capture matching patches".into(),
                attachments: Vec::new(),
                skills: Vec::new(),
            }
        )
        .await,
        Outcome::Ok
    );
    assert!(checkpoint(&mut client, thread, "work", 2).await);
    assert!(checkpoint(&mut client, thread, "documentation", 2).await);
    let answer = call(
        &mut client,
        Action::Git {
            thread,
            repository: "work".to_owned(),
            action: GitAction::Checkpoints,
        },
    )
    .await;
    let Outcome::Git {
        result: GitOutcome::Checkpoints { checkpoints },
    } = answer
    else {
        panic!("read primary turn checkpoints: {answer:?}");
    };
    let end = checkpoints
        .iter()
        .find(|item| item.turn == 2)
        .and_then(|item| item.turn_end)
        .expect("completed source turn in the primary checkpoint");
    (client, thread, end)
}

#[tokio::test]
async fn a_viewed_mark_follows_its_repository_through_a_runner_restart() {
    let mut kit = Kit::unstarted(CLAUDE_TURNS);
    let (mut client, thread, end) = checkpoint_matching_patches(&mut kit).await;
    let first = patch(&mut client, thread, "documentation", end).await;
    assert_eq!(first.state, ViewState::Unviewed);
    assert_eq!(
        patch(&mut client, thread, "work", end).await.state,
        ViewState::Unviewed
    );
    let view = ViewRequest {
        thread,
        scope: ViewScope::Turn { turn: 2 },
        path: first.path,
        proof: first.proof,
        viewed: true,
    };
    assert!(matches!(
        mark(&mut client, "work", view.clone()).await,
        Outcome::Refused { .. }
    ));
    assert!(matches!(
        call(&mut client, Action::WorkspaceViewed(view.clone())).await,
        Outcome::Refused { .. }
    ));
    assert_eq!(
        mark(&mut client, "documentation", view.clone()).await,
        Outcome::Ok
    );
    kit.end_runner();
    kit.start();
    let mut resumed = kit.client().await;
    assert!(matches!(
        mark(&mut resumed, "documentation", view).await,
        Outcome::Refused { .. }
    ));
    assert_eq!(
        patch(&mut resumed, thread, "documentation", end)
            .await
            .state,
        ViewState::Viewed
    );
    assert_eq!(
        patch(&mut resumed, thread, "work", end).await.state,
        ViewState::Unviewed
    );
}
