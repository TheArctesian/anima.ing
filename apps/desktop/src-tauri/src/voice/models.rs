//! The voice models of this Mac. The daemon program does the work: it knows the folders and the files (VOC-022).

use std::{sync::atomic::AtomicBool, time::Duration};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::VoiceError;
use crate::daemon::{
    placement::destination,
    run::{Run, daemon_env, output},
};

const DEADLINE: Duration = Duration::from_secs(120);
const MAX_ANSWER: u64 = 64 << 10;

/// What `anima-daemon voice-models show --json` gives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Models {
    pub on: bool,
    pub speech: Job,
    pub choice: Job,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub copy: Option<Uuid>,
    pub state: String,
    pub reason: Option<String>,
}

fn run(args: &[&str]) -> Option<Vec<u8>> {
    let home = crate::user_folders::home()?;
    let run = Run {
        program: &destination(&home),
        args,
        input: None,
        env: &daemon_env(&home, |name| std::env::var_os(name)),
        deadline: DEADLINE,
        stop: &AtomicBool::new(false),
    };
    output(&run, MAX_ANSWER).ok()
}

/// `None` when this Mac has no daemon, or one from before voice models.
pub fn read() -> Option<Models> {
    serde_json::from_slice(&run(&["voice-models", "show", "--json"])?).ok()
}

/// Keeps these copies loaded. The person clicked in the application, so the daemon needs no terminal.
///
/// # Errors
/// [`VoiceError::Models`] when a copy is not on this Mac or its files do not read.
pub fn turn_on(speech: Uuid, choice: Option<Uuid>) -> Result<(), VoiceError> {
    let (speech, choice) = (speech.to_string(), choice.map(|copy| copy.to_string()));
    let mut args = vec!["voice-models", "on", "--application", "--speech", &speech];
    if let Some(choice) = &choice {
        args.extend(["--choice", choice]);
    }
    run(&args).map(drop).ok_or(VoiceError::Models)
}

/// Asks the daemon to load a stopped model now, in place of its wait. The person pressed the key in the application.
///
/// # Errors
/// [`VoiceError::Models`] when the daemon program does not do it, for example one from before this order.
pub fn ask_again() -> Result<(), VoiceError> {
    run(&["voice-models", "again", "--application"])
        .map(drop)
        .ok_or(VoiceError::Models)
}

/// # Errors
/// [`VoiceError::Models`] when the daemon program does not do it.
pub fn turn_off() -> Result<(), VoiceError> {
    run(&["voice-models", "off"])
        .map(drop)
        .ok_or(VoiceError::Models)
}
