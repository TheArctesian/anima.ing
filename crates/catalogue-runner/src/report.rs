//! The report of one test: fixed codes, names of the recipe and measurements, never an
//! error text of the engine or a value of the environment file.

use serde::Serialize;

/// Why the test says nothing about the application.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[serde(rename_all = "kebab-case")]
pub enum NotRun {
    #[error("the engine holds a container, a volume or a network")]
    EngineNotEmpty,
    #[error("the engine did not answer")]
    EngineNotUsable,
    #[error("the static test refuses the recipe")]
    RecipeRefused,
    #[error("the machine gave no random value")]
    NoRandomValue,
    #[error("the files of the test could not be written")]
    FilesNotWritten,
    #[error("the files of the test could not be deleted")]
    FilesNotDeleted,
    #[error("an image could not be downloaded")]
    DownloadFailed,
    #[error("a signal ended the test")]
    Interrupted,
}

/// What was wrong with the application.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// Compose could not start it.
    NotStarted,
    /// A service did not run, or its health check did not pass, in the limit.
    NotHealthy,
    /// Each service was ready, and the test of the entry got no healthy answer in the limit.
    NoAnswer,
    /// A file in a volume was gone after the restart.
    FileLost,
    /// Something of the project was there after the removal.
    LeftBehind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Step {
    Install,
    Restart,
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "result", rename_all = "kebab-case")]
pub enum Outcome {
    Passed,
    Failed { step: Step, reason: Reason },
    NotRun { reason: NotRun },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Bytes {
    pub name: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VolumeUse {
    pub name: String,
    /// As the engine writes it, for example `1.25MB`.
    pub size: String,
}

/// The state of a service when the test ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EndState {
    pub service: String,
    pub status: String,
    pub health: Option<String>,
    pub exit_code: i64,
    pub out_of_memory: bool,
    pub restarts: u32,
}

/// What the test measured; absent when it ended before.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Measured {
    pub download_seconds: Option<u64>,
    /// From the start of the application to its first healthy answer.
    pub answer_seconds: Option<u64>,
    pub answer_again_seconds: Option<u64>,
    /// The sum of the peak of each container, which is more than a peak of all together.
    pub peak_memory_bytes: Option<u64>,
    pub images: Vec<Bytes>,
    pub volumes: Vec<VolumeUse>,
    /// The volumes that kept a file through the restart.
    pub kept_volumes: Vec<String>,
    pub services: Vec<EndState>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub schema: u32,
    pub entry: String,
    /// The version, the revision and the images that were tested.
    pub version: String,
    pub revision: u32,
    pub images: Vec<String>,
    pub outcome: Outcome,
    /// Nothing of the test is left on the engine.
    pub removed: bool,
    pub measured: Measured,
}
