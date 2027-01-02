//! The local socket between a client of this computer (the `anima` command, the desktop shell)
//! and the thread runner of the daemon (TH12, THR-128): one line of JSON for each frame.
//!
//! Pure: the frames and the place of the socket. The runner and the clients do the I/O.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::drive::{Answer, DriveEvent, Effort, Mode, Program, Request};

pub mod attach;
mod limits;
mod listing;
mod outcome;
mod programs;
mod project;
mod queue;
mod refusal;
mod shelf;
pub mod terminal;
mod thread;
pub mod workflow;
mod workspace;
pub use limits::{Guidance, Limits, OVER_LIMIT};
pub use listing::{BadChange, BadTitle, Listing, ListingChange, MAX_TITLE};
pub use outcome::Outcome;
pub use programs::{
    AccountRow, BadProfile, LONGEST_SIGN_IN, ListState, MAX_DESCRIPTION, MAX_FOLDER, MAX_HANDLE,
    MAX_PROFILES, ModelRow, OneTime, ProfileRow, ProgramState, SignInPhase, SignInRow, SignInWith,
    USUAL, code_ok, copilot_page, device_page, handle_ok, key_ok, page_ok,
};
pub use project::{BadProject, MAX_PROJECTS, Project, ProjectChange, changed as project_changed};
pub use queue::{LastTurn, MOST_QUEUED, MOST_QUEUED_BYTES, Queued};
pub use refusal::Refusal;
pub use shelf::{Activity, MOST_SNOOZE, Marks, SETTLE_AFTER, Shelf};
pub use thread::{Lineage, ProgramEnd, ProviderAddress, RunState, ThreadRow, folder};
pub use workspace::{Workspace, WorkspaceKind};

/// The most bytes of one frame of a client.
pub const MAX_FRAME: usize = 4 * 1024 * 1024;

/// The name of the socket file in the folder of the threads of the daemon.
pub const SOCKET: &str = "runner.sock";

/// A call of a client, with an ID that the client chose. The action is beside the ID in one
/// object, so no action has a field named `id` or `call`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Call {
    pub id: u64,
    #[serde(flatten)]
    pub action: Action,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "call", rename_all = "snake_case")]
pub enum Action {
    LocalWorkflow {
        workflow: workflow::Action,
    },
    /// Explicit user actions on a registered local worktree terminal.
    LocalTerminal {
        terminal: terminal::Action,
    },
    /// The threads that the runner started, with their state.
    List,
    /// The updates of each thread from now on, after the updates that the runner keeps of it.
    Watch,
    /// A new thread in a folder that the person chose at this computer (THR-041). An empty
    /// `folder` is "No project": the runner makes a new empty folder for the thread.
    Start {
        program: Program,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provider_address: Option<ProviderAddress>,
        folder: PathBuf,
        #[serde(default)]
        mode: Mode,
        model: Option<String>,
        effort: Option<Effort>,
        /// A speed of the model other than the standard one: one of its `speeds` (TH117).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        speed: Option<String>,
        prompt: String,
        /// A different copy of the program than the first on the `PATH` of the login: one of
        /// the copies the runner finds (TH97).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        program_path: Option<PathBuf>,
        /// The key of the draft whose files go with the first prompt (TH111).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        draft: Option<Uuid>,
        /// The files of the draft for the first prompt, in the order of the person.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attachments: Vec<Uuid>,
        /// "New worktree": the runner makes a worktree of its own for the thread from the
        /// repository at `folder`, and starts the program there (TC7, TH116).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        worktree: bool,
        /// The branch that the worktree starts from; `HEAD` of the project when `None`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base: Option<String>,
        /// The handle of the account profile of the program (R-784); the default profile of the
        /// program when `None`. An unknown handle refuses the start.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
    },
    /// An `AnimaOS` owner supplies a durable thread identity before dispatch. Only
    /// the root-authenticated managed socket accepts this wrapper, and `start`
    /// must be a direct Start without a new worktree.
    StartManaged {
        thread: Uuid,
        start: Box<Action>,
    },
    /// The person opens a read-only native Codex side chat at a known completed turn.
    SideChat {
        parent: Uuid,
        source_turn: String,
    },
    /// A prompt to a thread: to its running turn, or as a new turn, with the files that the
    /// person attached for it (TH111).
    Send {
        thread: Uuid,
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attachments: Vec<Uuid>,
        /// Codex: skills of the last `commands` answer of the thread (TH117).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        skills: Vec<crate::drive::ChosenSkill>,
    },
    /// The answer of the person to a request of the program (THR-030).
    Answer {
        thread: Uuid,
        request: Uuid,
        answer: Answer,
    },
    /// Stops the running turn; the program stays (THR-049).
    Interrupt {
        thread: Uuid,
    },
    /// Ends the program of the thread and each process below it (THR-049).
    Stop {
        thread: Uuid,
    },
    /// The person raised the soft limit (THR-114).
    RaiseLimit,
    /// What each program of this computer said of its account (THR-132). Only for a client of
    /// the same user: the name of an account is often an address of the person.
    Accounts,
    /// The account profiles of each program, with the usual folder of each (R-784).
    Profiles,
    /// The person adds an account profile (R-784): only the person, as a start. The runner makes
    /// the folder when it is not there, and never moves, links or deletes it.
    AddProfile {
        program: Program,
        handle: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        description: Option<String>,
        folder: PathBuf,
    },
    /// The person chooses the profile that a start of `program` uses when it names none;
    /// [`USUAL`] is the usual folder.
    DefaultProfile {
        program: Program,
        handle: String,
    },
    /// What the project files of a folder make the program do with no question, to show before
    /// a thread starts there (THR-046).
    Folder {
        folder: PathBuf,
    },
    /// How the person lists each thread (TH46).
    Listings,
    /// A change of how the person lists a thread (TH46): only the person makes it.
    ChangeListing {
        thread: Uuid,
        change: ListingChange,
    },
    /// The person signs a program of this computer in, in the flow of its vendor (THR-358). With
    /// `again`, also when it is signed in.
    SignIn {
        program: Program,
        with: SignInWith,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        again: bool,
        /// Only for a sign-in that [`SignInWith::needs_key`]; the program keeps it, the runner not.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<OneTime>,
    },
    /// How the newest sign-in stands.
    SignInState,
    CancelSignIn,
    /// The first prompt of a thread that stopped because nobody was signed in goes again, in a new
    /// thread that takes the place of `thread` (THR-358).
    SendAgain {
        thread: Uuid,
    },
    /// The newest list of models that each program named (TH104).
    Models,
    /// The commands and the skills of a program (TH117): of a thread, or of a program in a
    /// folder before any thread runs there. Give `thread`, or `program` and `folder`.
    Commands {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        thread: Option<Uuid>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        program: Option<Program>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<PathBuf>,
    },
    /// Codex compacts the context of a thread (TH117). Claude Code takes `/compact` as a prompt.
    Compact {
        thread: Uuid,
    },
    /// The updates that the runner keeps of a thread with a number below `before`, at most
    /// `most` of them, the newest of them (TH106).
    Earlier {
        thread: Uuid,
        before: u64,
        most: usize,
    },
    /// A bounded, redacted transcript projection for the root managed Code owner.
    ManagedTranscript {
        thread: Uuid,
        after: u64,
    },
    /// Count live threads waiting for a person in the managed workspace.
    ManagedAttention,
    /// The projects of this computer (TH107).
    Projects,
    /// Create and register a new local Git project (TH60A); only the person.
    CreateProject {
        folder: PathBuf,
        name: Option<String>,
    },
    /// Clone an anonymous HTTPS remote into a new local folder (TH60B); only the person.
    CloneProject {
        folder: PathBuf,
        name: Option<String>,
        url: String,
    },
    /// A change of the projects (TH107): only the person makes it.
    ChangeProject {
        change: ProjectChange,
    },
    /// The files and folders of the working folder of a thread that match `query`, at most
    /// `most`, which is at most 200 (TH108): the `@` list of the composer. Only the person asks it.
    Files {
        thread: Uuid,
        #[serde(default)]
        query: String,
        most: usize,
    },
    /// A local desktop person's preview of one file from a recorded workspace (TH67).
    WorkspaceFile {
        thread: Uuid,
        path: String,
    },
    /// The folders in one folder of this computer, so that the person can choose a project by
    /// browsing (TH113): names only, never a file, a link or what a folder holds. Hidden folders
    /// only when `hidden`. Only the person asks it.
    Folders {
        folder: PathBuf,
        #[serde(default)]
        hidden: bool,
    },
    /// A prompt that waits for the running turn to end, then goes as the next turn (TH109).
    Queue {
        thread: Uuid,
        text: String,
    },
    /// New words for a prompt that waits (TH109).
    Requeue {
        thread: Uuid,
        queued: Uuid,
        text: String,
    },
    /// Takes a prompt that waits out of the queue (TH109).
    Unqueue {
        thread: Uuid,
        queued: Uuid,
    },
    /// Sends a prompt that waits now: into the running turn, or as the next turn (TH109).
    SendQueued {
        thread: Uuid,
        queued: Uuid,
    },
    /// Changes the model, the effort or the mode of a thread (TH110): the row says it when the
    /// program has it.
    Set {
        thread: Uuid,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effort: Option<Effort>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mode: Option<Mode>,
        /// A speed of the model: one of its `speeds`, or `default` for the standard one (TH117).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        speed: Option<String>,
    },
    /// The first part of a file for a prompt, in base64 (TH111): the whole file has `size`
    /// bytes. Only the person attaches.
    Attach {
        thread: Uuid,
        name: String,
        mime: String,
        size: u64,
        bytes: String,
        /// `thread` is the key of a draft that the page made, not a thread: the files wait for
        /// the start that names it (TH111).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        draft: bool,
    },
    /// The next part of a file that is not complete yet, in base64 (TH111).
    AttachMore {
        thread: Uuid,
        attachment: Uuid,
        bytes: String,
    },
    /// Drops a file that did not go with a prompt yet (TH111).
    Unattach {
        thread: Uuid,
        attachment: Uuid,
    },
    /// Read a summary from the worktree of the socket peer's own live thread.
    GitRead(crate::git::read::Request),
    /// Read changes for the person from the registered worktree of a selected local thread.
    WorkspaceChanges(crate::git::workspace::Request),
    /// Get the forge page for the selected local worktree of the person.
    WorkspacePullRequest(crate::git::workspace::PullRequest),
    WorkspaceViewed(crate::git::workspace::ViewRequest),
    WorkspaceReview(crate::git::workspace::ReviewRequest),
    /// An action on the worktree of one repository of a thread (TC7, TH116): the Git engine of
    /// the runner does it. The new tag requires retirement and complete review support.
    #[serde(rename = "git_v2", alias = "git")]
    Git {
        thread: Uuid,
        repository: String,
        #[serde(flatten)]
        action: crate::git::GitAction,
    },
    /// The letters between the threads of the tree of `thread`, oldest first (THR-072, THR-201).
    Letters {
        thread: Uuid,
    },
    /// The person lets the tree of `thread` go on after its limit of letters or turns held it
    /// (THR-110): its held letters are queued again.
    ReleaseTree {
        thread: Uuid,
    },
    /// The answer of the person to the question at a soft limit of the tree of `thread`
    /// (THR-114): a yes raises the limits one step and starts each start that waited and now
    /// fits; a no keeps the limits and drops the starts that waited.
    AnswerLimit {
        thread: Uuid,
        raise: bool,
    },
    /// The person approves the work of the child `thread`: the check "a person approved" of its
    /// next report passes (THR-202).
    ApproveDone {
        thread: Uuid,
    },
    /// The version of the daemon of the runner (HMD-055). A runner from before this call closes
    /// the connection at it, which says that it is older.
    Version,
}

/// A frame of the runner to a client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "frame", rename_all = "snake_case")]
pub enum Reply {
    Done { id: u64, result: Outcome },
    Update(Box<Update>),
}

/// One update of one thread, in the order the runner made them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Update {
    pub thread: Uuid,
    pub seq: u64,
    #[serde(flatten)]
    pub change: Change,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "change", rename_all = "snake_case")]
pub enum Change {
    /// Something the program said. A request of the program comes as [`Change::Asked`].
    Said { event: DriveEvent },
    /// The program asks the person; `request` is the ID of the runner for the answer.
    Asked { request: Uuid, detail: Request },
    /// A request is closed: answered, or gone with its process or turn.
    Closed { request: Uuid, why: String },
    /// A prompt the runner sent, with where it came from (THR-042).
    Prompt {
        text: String,
        source: String,
        /// How many images went with the prompt, and the names of the other files (TH111).
        #[serde(default, skip_serializing_if = "attach::is_zero")]
        images: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        files: Vec<String>,
    },
    /// The state of a thread changed. The row is boxed: it is the largest part of a change.
    State {
        state: RunState,
        row: Box<ThreadRow>,
    },
}

#[cfg(test)]
mod call_tests;
