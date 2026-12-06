use super::*;
use crate::git::{GitAction, GitOutcome, Scope};

#[test]
fn th116_a_git_answer_reads_back_from_its_frame() {
    let done = Reply::Done {
        id: 42,
        result: Outcome::Git {
            result: GitOutcome::Reverted {
                turn: 2,
                undo: "b2".to_owned(),
            },
        },
    };
    let frame = serde_json::to_string(&done).expect("a frame");
    let read: Reply =
        serde_json::from_str(&frame).unwrap_or_else(|error| panic!("{frame}: {error}"));
    assert_eq!(read, done, "{frame}");
}

#[test]
fn tc7_git_legacy_removal_frames_are_accepted_but_never_sent_to_older_runners() {
    let old_frame = serde_json::json!({
        "id": 4,
        "call": "git",
        "thread": "c30b92dd-5d0d-40e2-978e-3f26d0cf9af1",
        "repository": "fixture",
        "git": "remove"
    });
    let read: Call = serde_json::from_value(old_frame).expect("legacy request");
    assert!(matches!(
        read.action,
        Action::Git {
            action: GitAction::Remove,
            ..
        }
    ));
    assert_eq!(
        serde_json::to_value(read).expect("new request")["call"],
        "git_v2"
    );
}

#[test]
fn tc7_w3_the_git_read_frame_refuses_caller_selected_identity() {
    for selector in ["thread", "device", "credential"] {
        let mut frame = serde_json::json!({
            "id": 1, "call": "git_read", "repository": "work", "read": {"operation":"status"}
        });
        frame[selector] = serde_json::json!("fixture-selector");
        assert!(serde_json::from_value::<Call>(frame).is_err(), "{selector}");
    }
}

#[test]
fn workspace_git_actions_cannot_name_a_repository() {
    let wire = serde_json::json!({
        "id": 1,
        "call": "workspace_changes",
        "thread": Uuid::nil(),
        "scope": { "scope": "uncommitted" },
        "repository": "/another-worktree"
    });
    assert!(serde_json::from_value::<Call>(wire).is_err());
    for extra in ["repository", "url"] {
        let mut wire = serde_json::json!({
            "id": 1,
            "call": "workspace_pull_request",
            "thread": Uuid::nil(),
        });
        wire[extra] = serde_json::json!("untrusted selector");
        assert!(serde_json::from_value::<Call>(wire).is_err(), "{extra}");
    }
}

#[test]
fn th43_adds_a_patch_bound_comment_through_the_nested_person_action() {
    let frame = serde_json::json!({
        "id": 42, "call": "workspace_review", "thread": Uuid::nil(),
        "review": {
            "kind": "add", "id": Uuid::max(), "scope": { "scope": "thread" }, "path": "note.txt",
            "proof": "signed patch", "patch": "@@ -0,0 +1 @@\n+note", "side": "new",
            "line": 1, "text": "read the note"
        }
    });
    let call: Call = serde_json::from_value(frame.clone()).expect("read the nested comment");
    assert_eq!(serde_json::to_value(call).expect("send it back"), frame);
}

pub(super) fn review_send() -> Action {
    Action::WorkspaceReview(crate::git::workspace::ReviewRequest {
        thread: Uuid::nil(),
        repository: None,
        review: crate::git::workspace::ReviewAction::Send(crate::git::workspace::ReviewSend {
            id: Uuid::nil(),
            scope: crate::git::workspace::ViewScope::Thread,
            message: "Check the patch".into(),
            notes: vec![Uuid::max()],
        }),
    })
}

pub(super) fn workspace_calls() -> Vec<Action> {
    let thread = Uuid::from_u128(7);
    vec![
        Action::GitRead(crate::git::read::Request {
            repository: "app".to_owned(),
            read: crate::git::read::Read::Status,
        }),
        Action::WorkspaceRepository(crate::control::repositories::Request {
            thread,
            read: crate::control::repositories::Read::Files {
                repository: "app".to_owned(),
                query: "readme".to_owned(),
                most: 20,
            },
        }),
        Action::WorkspaceRepository(crate::control::repositories::Request {
            thread,
            read: crate::control::repositories::Read::Search {
                repository: "app".to_owned(),
                query: "needle".to_owned(),
            },
        }),
        Action::WorkspaceFile {
            thread,
            path: "src/main.rs".to_owned(),
        },
        Action::WorkspaceChanges(crate::git::workspace::Request {
            thread,
            scope: Scope::Uncommitted,
            turn_end: None,
        }),
        Action::Git {
            thread,
            repository: "app".to_owned(),
            action: GitAction::Changes {
                scope: Scope::Turn { turn: 3 },
                ignore_whitespace: true,
            },
        },
        Action::Git {
            thread,
            repository: "app".to_owned(),
            action: GitAction::Commit {
                message: "words".to_owned(),
                reviewed: "a1".to_owned(),
                files: Some(vec!["src/a.rs".to_owned()]),
                new_branch: None,
            },
        },
    ]
}

pub(super) fn view_marks() -> [Action; 2] {
    let primary = crate::git::workspace::ViewRequest {
        thread: Uuid::nil(),
        scope: crate::git::workspace::ViewScope::Turn { turn: 1 },
        path: "note.txt".to_owned(),
        proof: "proof".to_owned(),
        viewed: true,
    };
    [
        Action::WorkspaceViewed(primary.clone()),
        Action::WorkspaceRepositoryViewed(crate::control::repositories::ViewedRequest {
            repository: "other".into(),
            view: crate::git::workspace::ViewRequest {
                scope: crate::git::workspace::ViewScope::Thread,
                ..primary
            },
        }),
    ]
}
