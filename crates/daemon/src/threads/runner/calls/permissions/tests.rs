//! Who may make each call, one action at a time.

use std::path::PathBuf;

use agent_threads::control::{Action, ListingChange, ProjectChange};
use agent_threads::drive::{Answer, Mode, Program};
use agent_threads::git::{GitAction, Scope, workspace};
use uuid::Uuid;

fn git(action: GitAction) -> Action {
    Action::Git {
        thread: Uuid::nil(),
        repository: String::new(),
        action,
    }
}

fn start() -> Action {
    Action::Start {
        program: Program::ClaudeCode,
        provider_address: None,
        folder: PathBuf::new(),
        mode: Mode::FullAccess,
        model: None,
        effort: None,
        speed: None,
        prompt: String::new(),
        program_path: None,
        draft: None,
        attachments: Vec::new(),
        worktree: false,
        base: None,
        profile: None,
    }
}

/// The calls on threads, their requests and the limit that only the person makes.
fn person_only_on_threads(thread: Uuid, other: Uuid) -> Vec<Action> {
    vec![
        Action::Answer {
            thread,
            request: other,
            answer: Answer::Allow,
        },
        Action::RaiseLimit,
        start(),
        Action::StartManaged {
            thread,
            start: Box::new(start()),
        },
        Action::ChangeListing {
            thread,
            change: ListingChange::Remove,
        },
        Action::Commands {
            thread: Some(thread),
            program: None,
            folder: None,
        },
        Action::Compact { thread },
        Action::Letters { thread },
        Action::ReleaseTree { thread },
        Action::AnswerLimit {
            thread,
            raise: true,
        },
        Action::ApproveDone { thread },
        Action::Set {
            thread,
            model: None,
            effort: None,
            mode: Some(Mode::FullAccess),
            speed: None,
        },
        Action::Files {
            thread,
            query: String::new(),
            most: 10,
        },
        git(GitAction::Revert { turn: 1 }),
        git(GitAction::Push {
            default_branch_allowed: false,
        }),
    ]
}

/// The calls on projects, folders, the queue and the files of a prompt that only the
/// person makes.
fn person_only_on_projects_queue_and_files(thread: Uuid, other: Uuid) -> Vec<Action> {
    let folder = PathBuf::new;
    vec![
        Action::ChangeProject {
            change: ProjectChange::Remove { folder: folder() },
        },
        Action::CreateProject {
            folder: folder(),
            name: None,
        },
        Action::CloneProject {
            folder: folder(),
            name: None,
            url: String::new(),
        },
        Action::Folders {
            folder: folder(),
            hidden: false,
        },
        Action::Queue {
            thread,
            text: String::new(),
        },
        Action::Requeue {
            thread,
            queued: other,
            text: String::new(),
        },
        Action::Unqueue {
            thread,
            queued: other,
        },
        Action::SendQueued {
            thread,
            queued: other,
        },
        Action::Attach {
            thread,
            name: "a".to_owned(),
            mime: "text/plain".to_owned(),
            size: 1,
            bytes: "YQ==".to_owned(),
            draft: false,
        },
        Action::AttachMore {
            thread,
            attachment: other,
            bytes: String::new(),
        },
        Action::Unattach {
            thread,
            attachment: other,
        },
    ]
}

#[test]
fn pull_request_page_requires_the_local_person() {
    let action = Action::WorkspacePullRequest(workspace::PullRequest {
        thread: Uuid::nil(),
    });
    assert!(super::for_the_person(&action));
    assert!(super::allowed_socket(&action, false));
    assert!(!super::allowed_socket(&action, true));
}

#[test]
fn thr_358_only_the_local_person_signs_in_and_reads_the_page_of_a_sign_in() {
    let sign_in = Action::SignIn {
        program: Program::Copilot,
        with: agent_threads::control::SignInWith::GithubCopilot,
        again: false,
        key: None,
    };
    let thread = Uuid::nil();
    for action in [
        sign_in,
        Action::SignInState,
        Action::CancelSignIn,
        Action::SendAgain { thread },
    ] {
        assert!(super::for_the_person(&action), "{action:?}");
        assert!(super::allowed_socket(&action, false), "{action:?}");
        assert!(!super::allowed_socket(&action, true), "{action:?}");
    }
}

/// An agent may not approve itself, raise its own limit, start or reshape threads and
/// projects, change the queue (TH109), the model, effort or mode (TH110), the files of a
/// prompt (TH111), ask the files of a thread (TH108), or change a worktree (THR-049); it may
/// read earlier updates (TH108), read Git and send.
#[test]
fn th46_th108_th109_th110_th111_only_the_person_makes_person_only_calls() {
    let (thread, other) = (Uuid::nil(), Uuid::max());
    let agent_too = [
        Action::Earlier {
            thread,
            before: 1,
            most: 10,
        },
        Action::Send {
            thread,
            text: String::new(),
            attachments: Vec::new(),
            skills: Vec::new(),
        },
        git(GitAction::Status),
        git(GitAction::Checkpoints),
        git(GitAction::Changes {
            scope: Scope::Thread,
            ignore_whitespace: false,
        }),
    ];
    let person_only = person_only_on_threads(thread, other)
        .into_iter()
        .chain(person_only_on_projects_queue_and_files(thread, other))
        .chain([
            Action::WorkspaceChanges(workspace::Request {
                thread,
                scope: Scope::Uncommitted,
                turn_end: None,
            }),
            Action::WorkspaceViewed(workspace::ViewRequest {
                thread,
                scope: workspace::ViewScope::Thread,
                path: "notes.txt".into(),
                proof: String::new(),
                viewed: true,
            }),
            Action::WorkspaceReview(workspace::ReviewRequest {
                thread,
                review: workspace::ReviewAction::Remove { id: other },
            }),
        ]);
    for action in person_only {
        assert!(
            super::for_the_person(&action),
            "only the person: {action:?}"
        );
    }
    for action in agent_too {
        assert!(!super::for_the_person(&action), "an agent too: {action:?}");
    }
}
