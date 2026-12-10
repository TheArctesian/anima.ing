//! Each call reads back after it went as one frame: its fields sit beside the ID of the call, so
//! a field that the call has too would make the frame unreadable (TH109, TH111).

use std::path::PathBuf;

use uuid::Uuid;

use super::{Action, Call, ListingChange, Outcome, ProjectChange, Reply};
use crate::drive::{Answer, ChosenSkill, Mode, Program};
use crate::git::{GitAction, GitOutcome, Scope};

/// A start that names each part it can: a worktree, its base and an account profile (R-784).
fn start() -> Action {
    Action::Start {
        provider_address: None,
        program: Program::Codex,
        folder: PathBuf::from("/work"),
        mode: Mode::Ask,
        model: None,
        effort: None,
        speed: Some("fast".to_owned()),
        prompt: "words".to_owned(),
        program_path: None,
        draft: None,
        attachments: Vec::new(),
        worktree: true,
        base: Some("main".to_owned()),
        profile: Some("work".to_owned()),
    }
}

/// One of each call that reads, or that starts or drives a thread.
fn reads() -> Vec<Action> {
    let thread = Uuid::from_u128(7);
    let other = Uuid::from_u128(8);
    let text = || "words".to_owned();
    let mut calls = vec![
        Action::List,
        Action::Watch,
        start(),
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

/// One of each call on the account profiles (R-784).
fn profiles() -> Vec<Action> {
    vec![
        Action::Profiles,
        Action::AddProfile {
            program: Program::ClaudeCode,
            handle: "work".to_owned(),
            description: Some("words".to_owned()),
            folder: PathBuf::from("/home/a/.claude-work"),
        },
        Action::DefaultProfile {
            program: Program::Codex,
            handle: "work".to_owned(),
        },
    ]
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
        Action::GitRead(crate::git::read::Request {
            repository: "app".to_owned(),
            read: crate::git::read::Read::Status,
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

/// The number of each kind of call. The match names each kind, so a new kind does not build
/// until it has a number here; the test then fails until it is in a list above.
const fn kind(action: &Action) -> usize {
    match action {
        Action::List => 0,
        Action::Watch => 1,
        Action::Start { .. } => 2,
        Action::Send { .. } => 3,
        Action::Answer { .. } => 4,
        Action::Interrupt { .. } => 5,
        Action::Stop { .. } => 6,
        Action::RaiseLimit => 7,
        Action::Accounts => 8,
        Action::Folder { .. } => 9,
        Action::Listings => 10,
        Action::ChangeListing { .. } => 11,
        Action::Models => 12,
        Action::Earlier { .. } => 13,
        Action::Projects => 14,
        Action::ChangeProject { .. } => 15,
        Action::Files { .. } => 16,
        Action::Queue { .. } => 17,
        Action::Requeue { .. } => 18,
        Action::Unqueue { .. } => 19,
        Action::SendQueued { .. } => 20,
        Action::Set { .. } => 21,
        Action::Attach { .. } => 22,
        Action::AttachMore { .. } => 23,
        Action::Unattach { .. } => 24,
        Action::Folders { .. } => 25,
        Action::Git { .. } => 26,
        Action::Version => 27,
        Action::Commands { .. } => 28,
        Action::Compact { .. } => 29,
        Action::CreateProject { .. } => 30,
        Action::StartManaged { .. } => 31,
        Action::SideChat { .. } => 38,
        Action::LocalTerminal { .. } => 39,
        Action::ManagedTranscript { .. } => 32,
        Action::ManagedAttention => 33,
        Action::CloneProject { .. } => 34,
        Action::GitRead(_) => 35,
        Action::WorkspaceChanges(_) => 36,
        Action::WorkspaceFile { .. } => 37,
        Action::WorkspaceViewed(_) => 40,
        Action::WorkspaceReview(_) => 41,
        Action::WorkspacePullRequest(_) => 42,
        Action::LocalWorkflow { .. } => 43,
        Action::Profiles => 44,
        Action::AddProfile { .. } => 45,
        Action::DefaultProfile { .. } => 46,
    }
}

const KINDS: usize = 47;

#[test]
fn th109_each_call_reads_back_from_its_frame() {
    let mut named = [false; KINDS];
    for action in reads()
        .into_iter()
        .chain(profiles())
        .chain(changes())
        .chain(lists())
        .chain(files())
        .chain([Action::SideChat {
            parent: Uuid::nil(),
            source_turn: "selected-turn".into(),
        }])
        .chain([Action::WorkspaceViewed(
            crate::git::workspace::ViewRequest {
                thread: Uuid::nil(),
                scope: crate::git::workspace::ViewScope::Turn { turn: 1 },
                path: "note.txt".to_owned(),
                proof: "proof".to_owned(),
                viewed: true,
            },
        )])
        .chain([
            git::review_send(),
            Action::LocalWorkflow {
                workflow: super::workflow::Action::Read {
                    id: Uuid::nil(),
                    thread: Uuid::nil(),
                },
            },
            Action::WorkspacePullRequest(crate::git::workspace::PullRequest {
                thread: Uuid::nil(),
            }),
        ])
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

mod git;
