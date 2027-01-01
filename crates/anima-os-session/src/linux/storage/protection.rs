//! Two-drive protection: what the drive job does, the plan for a drive, and the erase that the owner
//! confirmed. The storage program does the work and checks the confirmed drive again.
//!
//! Each refusal goes to the page as a code, and the page has the words.
mod request;
#[cfg(test)]
mod tests;

use crate::linux::{
    Error, Result, command,
    owner::{Nothing, absent, parsed},
    session::plain,
};
use request::{Erase, Plan};
use serde_json::{Value, json};
use std::{io::Read as _, path::Path};

const INVALID: &str = "Invalid drive request.";
const MOST_CODE: usize = 64;
const MOST_MESSAGE: usize = 400;
/// The reading of all drives has three minutes in `os/modules/drives.nix`.
const LOOK_SECONDS: u64 = 190;
/// A plan asks the wanted drive and the drives in use for their health.
const PLAN_SECONDS: u64 = 90;
const JOB_SECONDS: u64 = 45;

pub struct Programs<'a> {
    pub storage: &'a str,
    pub systemctl: &'a str,
    /// What the start rule chose, from `os/modules/start-drives.nix`.
    pub started: &'a str,
}

pub const INSTALLED: Programs<'static> = Programs {
    storage: super::STORAGE,
    systemctl: "systemctl",
    started: "/run/anima-drives/state",
};

pub async fn dispatch(programs: &Programs<'_>, operation: &str, args: &Value) -> Result<Value> {
    match operation {
        "drive-look" => look(programs, args).await,
        "drive-job" => job(programs, args).await,
        "drive-plan" => plan(programs, args).await,
        "drive-erase" => erase(programs, args).await,
        "drive-resume" => resume(programs, args).await,
        _ => Err(Error::Refused("Unsupported drive operation.")),
    }
}

/// Read the drives now, in the confined unit of the timer. It wakes no drive that sleeps.
async fn look(programs: &Programs<'_>, args: &Value) -> Result<Value> {
    parsed::<Nothing>(args, INVALID)?;
    let words = ["start", "anima-drive-health.service"];
    command::run(programs.systemctl, &words, None, LOOK_SECONDS).await?;
    Ok(json!({}))
}

async fn job(programs: &Programs<'_>, args: &Value) -> Result<Value> {
    parsed::<Nothing>(args, INVALID)?;
    let mut answer = programs
        .ask(&["operation", "status"], None, JOB_SECONDS)
        .await?;
    answer["start"] = json!(started(Path::new(programs.started)));
    Ok(answer)
}

async fn plan(programs: &Programs<'_>, args: &Value) -> Result<Value> {
    let Plan { kind, drive } = parsed(args, INVALID)?;
    let words = [kind.word(), "plan", "--drive", &drive];
    programs.ask(&words, None, PLAN_SECONDS).await
}

async fn erase(programs: &Programs<'_>, args: &Value) -> Result<Value> {
    let asked: Erase = parsed(args, INVALID)?;
    if !asked.typed_right() {
        return Err(coded(
            "last-four",
            "These are not the last four characters of the serial number.",
        ));
    }
    let input = serde_json::to_vec(&asked.confirmed())?;
    let words = [asked.kind.word(), "apply"];
    programs.ask(&words, Some(&input), PLAN_SECONDS).await
}

async fn resume(programs: &Programs<'_>, args: &Value) -> Result<Value> {
    parsed::<Nothing>(args, INVALID)?;
    programs
        .ask(&["operation", "resume"], None, JOB_SECONDS)
        .await
}

impl Programs<'_> {
    /// The one answer of the storage program, or its refusal with the code.
    async fn ask(&self, words: &[&str], input: Option<&[u8]>, seconds: u64) -> Result<Value> {
        let answer = command::refusable(self.storage, words, input, seconds)
            .await
            .map_err(told)?;
        match answer {
            Ok(text) => {
                let value: Value = serde_json::from_str(&text)?;
                if value["schema"] == 1 {
                    Ok(value)
                } else {
                    Err(UNKNOWN)
                }
            }
            Err((exit, text)) => Err(refused(exit, &text)),
        }
    }
}

const UNKNOWN: Error =
    Error::Refused("The drive program gave an answer that this console does not know.");

/// The code of the program, or a general one for its exit status when it gave no usable code.
fn refused(exit: i32, text: &str) -> Error {
    let answer: Value = serde_json::from_str(text).unwrap_or_default();
    let general = match exit {
        4 => "busy",
        5 => "plan-changed",
        _ => "refused",
    };
    let code = answer["refused"]
        .as_str()
        .filter(|code| well_formed(code))
        .unwrap_or(general);
    let message = answer["message"]
        .as_str()
        .and_then(|message| plain(message, MOST_MESSAGE));
    coded(
        code,
        &message.unwrap_or_else(|| "The server did not accept this.".to_owned()),
    )
}

fn well_formed(code: &str) -> bool {
    (1..=MOST_CODE).contains(&code.len())
        && code
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b'-')
}

fn coded(code: &str, message: &str) -> Error {
    Error::Coded {
        code: code.to_owned(),
        message: message.to_owned(),
    }
}

fn told(error: Error) -> Error {
    if absent(&error) {
        Error::Refused("This version of Anima OS cannot keep the files on two drives.")
    } else {
        error
    }
}

/// How this server started: on one drive, on both, or on one of two. The saved reading of the
/// drives can be from before the start.
fn started(state: &Path) -> &'static str {
    let mut text = String::new();
    let read = std::fs::File::open(state).and_then(|file| file.take(256).read_to_string(&mut text));
    if read.is_err() {
        return "unknown";
    }
    match text.split_whitespace().next() {
        Some("single") => "single",
        Some("both") => "both",
        Some("alone") => "alone",
        Some("joining") => "joining",
        Some("stopped") => "stopped",
        _ => "unknown",
    }
}
