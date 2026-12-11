//! The calls of a start and of the account profiles (R-784), for the test of the frames.

use std::path::PathBuf;

use super::super::Action;
use crate::drive::{Mode, Program};

/// A start that names each part it can: a worktree, its base and an account profile (R-784).
pub(super) fn start() -> Action {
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

/// One of each call on the account profiles (R-784).
pub(super) fn calls() -> Vec<Action> {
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
