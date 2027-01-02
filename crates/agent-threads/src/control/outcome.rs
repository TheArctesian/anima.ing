//! Results delivered for local thread-runner calls.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::files::FoundPath;

use super::{
    AccountRow, Limits, Listing, ModelRow, ProfileRow, ProgramState, Project, Refusal, SignInRow,
    ThreadRow, Update, terminal,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Outcome {
    LocalWorkflow {
        workflow: super::workflow::Outcome,
    },
    LocalTerminal {
        terminal: terminal::Outcome,
    },
    ManagedTranscript {
        snapshot: Box<crate::managed::Snapshot>,
    },
    ManagedAttention {
        waiting_threads: usize,
    },
    Ok,
    Started {
        thread: Uuid,
        /// The folder of the thread: for a start with no project, the new folder that the
        /// runner made for it (THR-041).
        #[serde(default)]
        folder: PathBuf,
    },
    Threads {
        threads: Vec<ThreadRow>,
        /// Words for the person while the holder is older than the daemon (TH98).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        holder: Option<String>,
    },
    Limits {
        limits: Limits,
    },
    Accounts {
        accounts: Vec<AccountRow>,
    },
    /// The newest sign-in since the runner started; absent when there was none (THR-358).
    SignIn {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sign_in: Option<SignInRow>,
    },
    /// The usual folder and the named profiles of each program (R-784).
    Profiles {
        profiles: Vec<ProfileRow>,
    },
    /// The notice of a folder, as lines for the person; empty when there is nothing to say.
    Folder {
        notice: Vec<String>,
    },
    /// The program of a stopped thread ended; `all_ended` is false when a process below it was
    /// still there or the walk could not run (THR-049).
    Stopped {
        all_ended: bool,
    },
    /// How the person lists each thread that has a listing (TH46).
    Listings {
        listings: Vec<Listing>,
    },
    /// The commands and the skills of a program (TH117). `pending` when the program did not
    /// name them yet: ask again later.
    Commands {
        #[serde(flatten)]
        lists: crate::drive::CommandLists,
        pending: bool,
    },
    Models {
        models: Vec<ModelRow>,
        /// Where the list of each program stands (TH117).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        programs: Vec<ProgramState>,
    },
    /// A file for a prompt took a part: it is complete when `received` is its size (TH111).
    Attached {
        id: Uuid,
        received: u64,
    },
    /// Oldest first; empty when the runner keeps nothing older.
    Earlier {
        updates: Vec<Update>,
    },
    Projects {
        projects: Vec<Project>,
    },
    /// The best match first (TH108); `more` when more paths matched than were asked.
    Files {
        paths: Vec<FoundPath>,
        #[serde(default)]
        more: bool,
    },
    WorkspaceFile {
        result: crate::files::FilePreview,
    },
    /// The folders in `folder`, by name; `folder` is its real path. `more` when it held more
    /// than the answer gives (TH113).
    Folders {
        folder: PathBuf,
        folders: Vec<String>,
        #[serde(default)]
        more: bool,
    },
    /// A peer-bound summary or a fixed refusal.
    GitRead {
        result: crate::git::read::Outcome,
    },
    WorkspaceChanges {
        result: crate::git::workspace::Outcome,
    },
    /// The answer of the Git engine to [`super::Action::Git`].
    Git {
        #[serde(flatten)]
        result: crate::git::GitOutcome,
    },
    /// The letters of a tree, oldest first; `held` names why the tree is held.
    Letters {
        letters: Vec<crate::tree::Letter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held: Option<String>,
    },
    /// The version of the daemon of the runner, as its `--version` prints it after the name.
    Version {
        version: String,
        #[serde(default)]
        workspace_changes: bool,
    },
    Refused {
        why: Refusal,
    },
}
