//! `anima-daemon voice-models <on | again | off | show>`: the person at this machine turns the voice models on (VOC-022).

use std::fmt::Write as _;
use std::io::IsTerminal as _;
use std::path::{Path, PathBuf};

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::folders::{Folders, Installation, layout};
use daemon_core::model_work::voice::published::{FILE, Reason, VERSION};
use daemon_core::model_work::voice::switch::{Agreed, Switch};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{agreed, switch};
use crate::config::home::{Home, HomeError};
use crate::config::private_file::{self, PrivateFileError};
use crate::model::address;

/// The names by which a program of an agent knows that an agent started it.
const AGENT: [&str; 3] = ["CLAUDECODE", "CLAUDE_CODE_ENTRYPOINT", "CODEX_SANDBOX"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Turn {
    On {
        speech: Option<Uuid>,
        choice: Option<Uuid>,
        /// The person clicked in the desktop application, so there is no terminal.
        application: bool,
    },
    /// A person asks for a stopped model now, in place of the wait of the daemon.
    Again {
        application: bool,
    },
    Off,
    Show {
        json: bool,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum VoiceError {
    #[error("{0}")]
    Home(#[from] HomeError),
    #[error("{0}")]
    File(#[from] PrivateFileError),
    #[error("{0}")]
    Switch(#[from] switch::SetError),
    #[error(
        "a person turns voice models on: run this in a terminal of your own, not in a thread of an agent"
    )]
    NotAPerson,
    #[error(
        "the daemon of this machine runs as a system service, and voice control cannot use its models yet"
    )]
    System,
    #[error("no folders for model work: set HOME")]
    NoFolders,
    #[error("the model {0} is not on this machine: pull it first (`anima model pull`)")]
    Missing(Uuid),
    #[error("the files of the model {copy} do not read: {}", .cause.as_str())]
    Files { copy: Uuid, cause: Cause },
    #[error("the answer could not be written: {0}")]
    Json(#[from] serde_json::Error),
}

impl Turn {
    #[must_use]
    pub fn parse(mut args: impl Iterator<Item = String>) -> Option<Self> {
        match args.next()?.as_str() {
            "on" => {
                let (mut speech, mut choice, mut application) = (None, None, false);
                while let Some(flag) = args.next() {
                    if flag == "--application" {
                        application = true;
                        continue;
                    }
                    let place = match flag.as_str() {
                        "--speech" => &mut speech,
                        "--choice" => &mut choice,
                        _ => return None,
                    };
                    let copy = Uuid::parse_str(&args.next()?).ok()?;
                    if place.replace(copy).is_some() {
                        return None;
                    }
                }
                (speech.is_some() || choice.is_some()).then_some(Self::On {
                    speech,
                    choice,
                    application,
                })
            }
            "again" => match (args.next().as_deref(), args.next()) {
                (None, None) => Some(Self::Again { application: false }),
                (Some("--application"), None) => Some(Self::Again { application: true }),
                _ => None,
            },
            "off" => args.next().is_none().then_some(Self::Off),
            "show" => match (args.next().as_deref(), args.next()) {
                (None, None) => Some(Self::Show { json: false }),
                (Some("--json"), None) => Some(Self::Show { json: true }),
                _ => None,
            },
            _ => None,
        }
    }
}

/// A guard, not a boundary: a program of the same user can write the file itself (VM-P3).
fn by_a_person(application: bool, env: impl Fn(&str) -> Option<String>) -> bool {
    (application || std::io::stdin().is_terminal()) && AGENT.iter().all(|name| env(name).is_none())
}

/// # Errors
/// [`VoiceError`] when a copy or a file does not read; the switch then stays as it was.
pub fn run(
    home: &Home,
    turn: &Turn,
    env: impl Fn(&str) -> Option<String>,
) -> Result<String, VoiceError> {
    match turn {
        Turn::On {
            speech,
            choice,
            application,
        } => {
            if !by_a_person(*application, &env) {
                return Err(VoiceError::NotAPerson);
            }
            home.ensure()?;
            on(home, (*speech, *choice), &folders(home, env)?)
        }
        Turn::Again { application } => {
            if !by_a_person(*application, &env) {
                return Err(VoiceError::NotAPerson);
            }
            home.ensure()?;
            switch::ask_again(home.dir())?;
            Ok(
                "The daemon tries a stopped voice model again in at most 15 seconds or so."
                    .to_owned(),
            )
        }
        Turn::Off => {
            home.ensure()?;
            switch::write(home.dir(), &Switch::off())?;
            Ok(
                "Voice models are off. The daemon unloads them in at most a minute or so."
                    .to_owned(),
            )
        }
        Turn::Show { json } => {
            let shown = shown(home, env)?;
            if *json {
                Ok(serde_json::to_string(&shown)?)
            } else {
                Ok(shown.words())
            }
        }
    }
}

fn folders(home: &Home, env: impl Fn(&str) -> Option<String>) -> Result<Folders, VoiceError> {
    if home.dir() == Path::new(crate::units::plan::SYSTEM_HOME) {
        return Err(VoiceError::System);
    }
    let installation = if cfg!(target_os = "macos") {
        Installation::MacUser
    } else {
        Installation::LinuxUser
    };
    layout(installation, env).ok_or(VoiceError::NoFolders)
}

/// Writes the exact files that the person agrees to.
pub(super) fn on(
    home: &Home,
    (speech, choice): (Option<Uuid>, Option<Uuid>),
    folders: &Folders,
) -> Result<String, VoiceError> {
    let read = |copy: Option<Uuid>| {
        copy.map(|copy| {
            agreed::read(&folders.models, copy).map_err(|cause| match cause {
                Cause::CopyUnknown | Cause::CopyNotReady => VoiceError::Missing(copy),
                cause => VoiceError::Files { copy, cause },
            })
        })
        .transpose()
    };
    let (speech, choice) = (read(speech)?, read(choice)?);
    let mut text = String::from("Voice models are on. The daemon keeps these files loaded:");
    for file in [&speech, &choice]
        .into_iter()
        .flatten()
        .flat_map(|a| &a.files)
    {
        let megabytes = file.size_bytes / 1_000_000;
        let _ = write!(text, "\n  {} ({megabytes} MB)", file.name);
    }
    text.push_str("\nSee their state with `anima voice models show`.");
    switch::write(home.dir(), &Switch::on(speech, choice))?;
    Ok(text)
}

/// What `show` gives: the choice of the person and the state that the voice program reads, never the key.
#[derive(Debug, Serialize)]
struct Shown {
    on: bool,
    speech: Job,
    choice: Job,
}

#[derive(Debug, Serialize)]
struct Job {
    copy: Option<Uuid>,
    state: String,
    reason: Option<Reason>,
}

/// The members of `voice.json` that `show` reads.
#[derive(Deserialize)]
struct Published {
    version: u8,
    speech: PublishedJob,
    choice: PublishedJob,
}

#[derive(Deserialize)]
struct PublishedJob {
    state: String,
    reason: Option<Reason>,
}

impl Job {
    fn of(agreed: Option<&Agreed>, published: Option<PublishedJob>) -> Self {
        let (state, reason) =
            published.map_or_else(|| ("off".to_owned(), None), |job| (job.state, job.reason));
        Self {
            copy: agreed.map(|agreed| agreed.copy),
            state,
            reason,
        }
    }

    fn words(&self, name: &str) -> String {
        let Some(copy) = self.copy else {
            return format!("{name}: no model chosen");
        };
        let reason = self
            .reason
            .and_then(|reason| serde_json::to_value(reason).ok())
            .and_then(|reason| reason.as_str().map(|word| format!(" ({word})")))
            .unwrap_or_default();
        // The person chose a model, and the daemon has not read that yet.
        let state = if self.state == "off" {
            "waiting for the daemon"
        } else {
            &self.state
        };
        format!("{name}: {state}{reason}, model {copy}")
    }
}

impl Shown {
    fn words(&self) -> String {
        if !self.on {
            return "Voice models are off.".to_owned();
        }
        let (speech, choice) = (self.speech.words("Speech"), self.choice.words("Choice"));
        format!("Voice models are on.\n{speech}\n{choice}")
    }
}

fn published(path: Option<PathBuf>) -> Option<Published> {
    let bytes = private_file::read(&path?.with_file_name(FILE)).ok()??;
    serde_json::from_slice::<Published>(&bytes)
        .ok()
        .filter(|published| published.version == VERSION)
}

fn shown(home: &Home, env: impl Fn(&str) -> Option<String>) -> Result<Shown, VoiceError> {
    let set = switch::read(home.dir())?.map(|set| set.switch);
    let (speech, choice) = match published(address::list_path(home.dir(), env)) {
        Some(published) => (Some(published.speech), Some(published.choice)),
        None => (None, None),
    };
    let named =
        |pick: fn(&Switch) -> &Option<Agreed>| set.as_ref().and_then(|set| pick(set).as_ref());
    Ok(Shown {
        on: set.as_ref().is_some_and(|set| set.on),
        speech: Job::of(named(|set| &set.speech), speech),
        choice: Job::of(named(|set| &set.choice), choice),
    })
}
