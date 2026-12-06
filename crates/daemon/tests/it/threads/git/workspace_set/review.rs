use agent_threads::control::repositories::{Read, Request, ViewedRequest};
use agent_threads::git::workspace::{
    Comment, NewComment, Outcome as Patch, ReviewAction, ReviewRequest, ReviewSend, Side,
    ViewRequest, ViewScope, ViewState, Viewable,
};
use agent_threads::git::{GitAction, GitOutcome, Scope};

use super::{
    Action, CLAUDE_TURNS, CODEX, Client, Kit, Outcome, Uuid, call, checkpoint, one_commit,
    start_registered,
};

async fn patch(client: &mut Client, thread: Uuid, repository: &str, end: u64) -> Viewable {
    inspected(client, thread, repository, end).await.0
}

async fn inspected(
    client: &mut Client,
    thread: Uuid,
    repository: &str,
    end: u64,
) -> (Viewable, String, Vec<Comment>) {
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
                comments,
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
        .and_then(|file| file.patch.as_ref())
        .expect("recorded textual patch");
    assert!(patch.contains("+identical edit"));
    let view = viewed
        .into_iter()
        .find(|file| file.path == "a")
        .expect("matching patch is reviewable");
    (view, patch.clone(), comments)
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

async fn comment(
    client: &mut Client,
    thread: Uuid,
    repository: &str,
    review: ReviewAction,
) -> Outcome {
    call(
        client,
        Action::WorkspaceReview(ReviewRequest {
            thread,
            repository: Some(repository.into()),
            review,
        }),
    )
    .await
}

#[tokio::test]
async fn review_comments_and_prompt_receipts_remain_with_the_selected_repository() {
    let mut kit = Kit::unstarted(CLAUDE_TURNS);
    let (mut client, thread, end) = checkpoint_matching_patches(&mut kit).await;
    let (view, patch, _) = inspected(&mut client, thread, "documentation", end).await;
    let note_id = Uuid::now_v7();
    let scope = ViewScope::Turn { turn: 2 };
    let add = ReviewAction::Add(NewComment {
        id: note_id,
        scope,
        path: view.path,
        proof: view.proof,
        patch,
        side: Side::New,
        line: 1,
        text: "Explain this documentation edit".into(),
    });
    assert!(matches!(
        comment(&mut client, thread, "work", add.clone()).await,
        Outcome::Refused { .. }
    ));
    assert_eq!(
        comment(&mut client, thread, "documentation", add).await,
        Outcome::Ok
    );
    assert!(matches!(
        comment(
            &mut client,
            thread,
            "work",
            ReviewAction::Remove { id: note_id }
        )
        .await,
        Outcome::Refused { .. }
    ));
    assert!(
        inspected(&mut client, thread, "work", end)
            .await
            .2
            .is_empty()
    );
    let send = ReviewAction::Send(ReviewSend {
        id: Uuid::now_v7(),
        scope,
        message: "Address my review comment".into(),
        notes: vec![note_id],
    });
    assert!(matches!(
        comment(&mut client, thread, "work", send.clone()).await,
        Outcome::Refused { .. }
    ));
    assert_eq!(
        comment(&mut client, thread, "documentation", send.clone()).await,
        Outcome::Ok
    );
    kit.end_runner();
    kit.start();
    let mut resumed = kit.client().await;
    assert!(matches!(
        comment(&mut resumed, thread, "work", send.clone()).await,
        Outcome::Refused { .. }
    ));
    assert_eq!(
        comment(&mut resumed, thread, "documentation", send).await,
        Outcome::Ok
    );
    assert!(
        inspected(&mut resumed, thread, "work", end)
            .await
            .2
            .is_empty()
    );
    let notes = inspected(&mut resumed, thread, "documentation", end)
        .await
        .2;
    assert_eq!(notes.len(), 1);
    assert_eq!((notes[0].id, notes[0].round), (note_id, Some(1)));
}
