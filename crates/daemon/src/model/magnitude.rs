//! Automatic single-device CUDA offload for sparse GGUF copies.
pub(in crate::model) use choice::{cards, compatible, spills};
mod choice;
pub(in crate::model) mod gguf;
pub(in crate::model) mod release;
mod resident;
pub(in crate::model) use resident::Resident;
mod api;
mod budget;
mod worker;

use std::path::PathBuf;
use std::time::Duration;

pub use budget::Budget;
use serde_json::Value;
use tokio::time::timeout;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("hardware measurements pending")]
    Pending,
    #[error("invalid folder, cache permissions or budget")]
    Usage,
    #[error("local file or process failure")]
    Io(#[from] std::io::Error),
    #[error("the archive does not match the pinned Linux x64 release")]
    Release,
    #[error("could not verify the private Magnitude listener")]
    Listener,
    #[error("invalid Magnitude response")]
    Protocol,
    #[error("Magnitude request failed with HTTP {0}")]
    Status(u16),
    #[error("Magnitude transport failed")]
    Transport,
    #[error("the folder must contain one supported local GGUF model")]
    Inventory,
    #[error("the CUDA device, context or memory budget does not match the plan")]
    Budget,
    #[error("Magnitude does not support this model")]
    Unsupported,
    #[error("Magnitude failed to load the requested instance")]
    Load,
    #[error("Magnitude worker shutdown failed")]
    Shutdown,
    #[error("the fixed text probe failed")]
    Probe,
    #[error("missing or empty completion")]
    Completion,
    #[error("Magnitude timed out")]
    Deadline,
}

type Result<T> = std::result::Result<T, Error>;

/// One local worker, one folder and an optional request after the fixed probe.
pub struct Setup {
    pub archive: PathBuf,
    pub folder: PathBuf,
    pub cache: PathBuf,
    pub budget: Budget,
    pub prompt: Option<String>,
}

impl Setup {
    fn prepare(&mut self) -> Result<()> {
        self.folder = self.folder.canonicalize()?;
        self.cache = self.cache.canonicalize()?;
        if !self.folder.is_dir()
            || self.folder.to_str().is_none()
            || !self.cache.is_dir()
            || self.cache.starts_with(&self.folder)
            || self.folder.starts_with(&self.cache)
            || self
                .prompt
                .as_ref()
                .is_some_and(|text| text.trim().is_empty() || text.len() > 8192)
        {
            return Err(Error::Usage);
        }
        Ok(())
    }
}

/// Launch the pinned ICN worker, load and probe one local model, then stop it.
/// No model, credential or address is registered with the hub.
///
/// # Errors
/// Returns a fixed diagnostic if setup, admission, inference or shutdown fails.
pub async fn run(mut setup: Setup) -> Result<Value> {
    setup.prepare()?;
    let scratch = tempfile::tempdir()?;
    worker::install(&setup.archive, scratch.path())?;
    let mut worker = worker::Worker::start(&setup, scratch.path())?;
    let outcome = tokio::select! {
        result = timeout(Duration::from_mins(20), worker.check(&setup)) =>
            result.unwrap_or(Err(Error::Deadline)),
        _ = tokio::signal::ctrl_c() => Err(Error::Io(std::io::ErrorKind::Interrupted.into())),
    };
    let shutdown = worker.shutdown().await;
    let mut report = outcome?;
    report["workerExit"] = Value::from(shutdown?);
    Ok(report)
}
