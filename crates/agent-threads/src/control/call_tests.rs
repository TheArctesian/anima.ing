//! Each call reads back after it went as one frame: its fields sit beside the ID of the call, so
//! a field that the call has too would make the frame unreadable (TH109, TH111).

use std::path::PathBuf;

use uuid::Uuid;

use super::{Action, Call, ListingChange, Outcome, ProjectChange, Reply};
use crate::drive::{Answer, ChosenSkill, Mode, Program};

mod kind;
use kind::{KINDS, kind};

/// One of each call that reads, or that starts or drives a thread.
fn reads() -> Vec<Action> {
    let thread = Uuid::from_u128(7);
    let other = Uuid::from_u128(8);
    let text = || "words".to_owned();
    let mut calls = vec![
        Action::List,
        Action::Watch,
        Action::Start {
            provider_address: None,
            program: Program::Codex,
            folder: PathBuf::from("/work"),
            mode: Mode::Ask,
            model: None,
            effort: None,
            speed: Some("fast".to_owned()),
            prompt: text(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: true,
            base: Some("main".to_owned()),
        },
        Action::Send {
            thread,
            text: text(),
            attachments: vec![other],
            skills: vec![ChosenSkill {
                name: "review".to_owned(),
                path: "/s/SKILL.md".to_owned(),
            }],
        },
        Action::Answer {
            thread,
            request: other,
            answer: Answer::Allow,
        },
        Action::Interrupt { thread },
        Action::Stop { thread },
        Action::RaiseLimit,
        Action::Accounts,
        Action::Version,
        Action::Folder {
            folder: PathBuf::from("/work"),
        },
        Action::Folders {
            folder: PathBuf::from("/work"),
            hidden: true,
        },
        Action::Listings,
        Action::ManagedAttention,
    ];
    let mut start = calls[2].clone();
    if let Action::Start { worktree, base, .. } = &mut start {
        *worktree = false;
        *base = None;
    }
    calls.push(Action::StartManaged {
        thread,
        start: Box::new(start),
    });
    calls
}

/// One of each call that changes a thread or how it is listed.
fn changes() -> Vec<Action> {
    let thread = Uuid::from_u128(7);
    let other = Uuid::from_u128(8);
    let text = || "words".to_owned();
    vec![
        Action::ChangeListing {
            thread,
            change: ListingChange::Remove,
        },
        Action::Earlier {
            thread,
            before: 9,
            most: 3,
        },
        Action::ManagedTranscript { thread, after: 9 },
        Action::Projects,
        Action::CreateProject {
            folder: PathBuf::from("/work/new"),
            name: None,
        },
        Action::CloneProject {
            folder: PathBuf::from("/work/clone"),
            name: None,
            url: "https://git.example.test/repo.git".to_owned(),
        },
        Action::ChangeProject {
            change: ProjectChange::Remove {
                folder: PathBuf::from("/work"),
            },
        },
        Action::Files {
            thread,
            query: text(),
            most: 5,
        },
        Action::Queue {
            thread,
            text: text(),
        },
        Action::Requeue {
            thread,
            queued: other,
            text: text(),
        },
        Action::Unqueue {
            thread,
            queued: other,
        },
        Action::SendQueued {
            thread,
            queued: other,
        },
        Action::Set {
            thread,
            model: Some("m".to_owned()),
            effort: None,
            mode: Some(Mode::Ask),
            speed: None,
        },
    ]
}

/// One of each call of the lists of the composer (TH117).
fn lists() -> Vec<Action> {
    let thread = Uuid::from_u128(7);
    vec![
        Action::Models,
        Action::Commands {
            thread: Some(thread),
            program: None,
            folder: None,
        },
        Action::Commands {
            thread: None,
            program: Some(Program::Codex),
            folder: Some(PathBuf::from("/work")),
        },
        Action::Compact { thread },
    ]
}

/// One of each call that sends a file for a prompt (TH111).
fn files() -> Vec<Action> {
    let thread = Uuid::from_u128(7);
    let other = Uuid::from_u128(8);
    vec![
        Action::Attach {
            thread,
            name: "a.png".to_owned(),
            mime: "image/png".to_owned(),
            size: 3,
            bytes: "AAAA".to_owned(),
            draft: false,
        },
        Action::AttachMore {
            thread,
            attachment: other,
            bytes: "AAAA".to_owned(),
        },
        Action::Unattach {
            thread,
            attachment: other,
        },
    ]
}

#[test]
fn th109_each_call_reads_back_from_its_frame() {
    let mut named = [false; KINDS];
    let mut start = reads()[2].clone();
    if let Action::Start { worktree, .. } = &mut start {
        *worktree = true;
    }
    for action in reads()
        .into_iter()
        .chain(changes())
        .chain(lists())
        .chain(files())
        .chain(git::workspace_calls())
        .chain([Action::StartWorkspace {
            start: Box::new(start),
            repositories: vec!["/work/docs".into()],
        }])
        .chain([Action::SideChat {
            parent: Uuid::nil(),
            source_turn: "selected-turn".into(),
        }])
        .chain([Action::StartChild {
            parent: Uuid::from_u128(8),
            request: Uuid::from_u128(6),
            brief: "a separate brief".into(),
        }])
        .chain(git::view_marks())
        .chain([
            git::review_send(),
            Action::LocalWorkflow {
                workflow: super::workflow::Action::Read {
                    id: Uuid::nil(),
                    thread: Uuid::nil(),
                },
            },
            Action::ExecutionReceipts {
                thread: Uuid::nil(),
            },
            Action::WorkspacePullRequest(crate::git::workspace::PullRequest {
                thread: Uuid::nil(),
            }),
        ])
        .chain([selected_fork()])
        .chain([Action::LocalTerminal {
            terminal: super::terminal::Action::Open {
                thread: Uuid::nil(),
                rows: 24,
                cols: 80,
            },
        }])
    {
        named[kind(&action)] = true;
        let call = Call { id: 42, action };
        let frame = serde_json::to_string(&call).expect("a frame");
        let read: Call =
            serde_json::from_str(&frame).unwrap_or_else(|error| panic!("{frame}: {error}"));
        assert_eq!(read, call, "{frame}");
    }
    assert_eq!(named, [true; KINDS]);
}

fn selected_fork() -> Action {
    Action::SelectedFork {
        parent: Uuid::nil(),
        fork: super::selected_fork::Action::Prepare {
            checkpoint: super::selected_fork::Checkpoint {
                source_turn: "provider-turn".into(),
                turn_end: 12,
                commit: "a".repeat(40),
            },
        },
    }
}

mod git;
