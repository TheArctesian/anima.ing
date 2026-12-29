//! Backups for the console. The backup program does the work and checks each request again.
//!
//! The recovery key goes to the program on its standard input and comes back in one answer. No
//! argument, error or record of the session holds it.
mod program;
mod request;
#[cfg(test)]
mod tests;

pub use program::Program;

use super::{Error, Result};
use program::{Call, Long};
use request::{
    Adopt, Copies, CopyPath, CopyThing, Drive, KeyOf, OneJob, OnePlace, OneThing, Run, Thing,
    empty, parsed,
};
use serde_json::{Value, json};

/// The most copies in one answer, newest first.
const MOST_COPIES: usize = 1_000;
/// A page of files, as the program makes them.
const MOST_FILES: usize = 1_000;

/// A drive that sleeps takes some seconds to answer.
const READ_SECONDS: u64 = 30;
/// Mounting a place and opening its copies with a key takes long, and longer on a slow drive.
const KEY_SECONDS: u64 = 120;

/// The state of the backups, for the first page. `seconds` is the most that it may take.
pub async fn status(program: &Program<'_>, seconds: u64) -> Result<Value> {
    program.answer(Call::new(&["status"], seconds)).await
}

pub async fn dispatch(program: &Program<'_>, operation: &str, args: Value) -> Result<Value> {
    let result = match operation {
        "backup-status" | "backup-places" | "backup-plan" | "backup-copies" | "backup-files" => {
            read(program, operation, args).await
        }
        "backup-key-create" | "backup-key-check" | "backup-adopt" => {
            key(program, operation, args).await
        }
        "backup-run"
        | "backup-run-all"
        | "backup-restore"
        | "backup-test"
        | "backup-cleanup-agree" => program.start(long(operation, args)?).await,
        _ => change(program, operation, args).await,
    };
    result.map_err(|error| match error {
        Error::Io(cause) if cause.kind() == std::io::ErrorKind::NotFound => {
            Error::Refused("This version of Anima OS does not make backups.")
        }
        other => other,
    })
}

async fn read(program: &Program<'_>, operation: &str, args: Value) -> Result<Value> {
    match operation {
        "backup-status" => {
            empty(&args)?;
            status(program, READ_SECONDS).await
        }
        "backup-places" => {
            empty(&args)?;
            let call = Call::new(&["place", "list"], KEY_SECONDS);
            program.answer(call).await
        }
        "backup-plan" => {
            let asked: OneThing = parsed(args)?;
            program.answer(of_thing("plan", asked.thing.as_ref())).await
        }
        "backup-copies" => {
            let asked: Copies = parsed(args)?;
            let mut call = of_thing("copies", asked.thing.as_ref());
            if asked.newest == Some(true) {
                call = call.and(&["--newest"]);
            }
            newest(program.answer(call).await?)
        }
        "backup-files" => {
            let asked: CopyPath = parsed(args)?;
            let words = ["files", asked.copy.as_str(), asked.path.as_str()];
            let mut call = Call::new(&words, KEY_SECONDS);
            if let Some(first) = asked.first {
                call = call.and(&["--first", &first.to_string()]);
            }
            page(program.answer(call).await?)
        }
        _ => Err(UNSUPPORTED),
    }
}

fn of_thing(action: &str, thing: Option<&Thing>) -> Call {
    let call = Call::new(&[action], KEY_SECONDS);
    match thing {
        Some(thing) => call.and(&[thing.as_str()]),
        None => call,
    }
}

async fn change(program: &Program<'_>, operation: &str, args: Value) -> Result<Value> {
    match operation {
        "backup-place-add" => {
            let drive: Drive = parsed(args)?;
            let call = Call::new(&["place", "add", "--input-fd", "0"], KEY_SECONDS);
            program.answer(call.input(drive.input()?)).await
        }
        "backup-place-forget" => {
            let place = confirmed_place(args)?;
            let call = Call::new(&["place", "forget", &place], READ_SECONDS);
            program.answer(call).await?;
            Ok(json!({"forgotten":true}))
        }
        "backup-take-over" => {
            let place = confirmed_place(args)?;
            // The person confirmed this in the console, and the program asks for the same words.
            let words = ["place", "take-over", &place, "--old-server-off"];
            let call = Call::new(&words, KEY_SECONDS);
            program.answer(call).await
        }
        "backup-cancel" => {
            let asked: OneJob = parsed(args)?;
            let call = Call::new(&["cancel", &asked.job.to_string()], READ_SECONDS);
            program.answer(call).await
        }
        _ => Err(UNSUPPORTED),
    }
}

/// The calls that take or give the recovery key.
async fn key(program: &Program<'_>, operation: &str, args: Value) -> Result<Value> {
    let call = match operation {
        "backup-key-create" => {
            let place = parsed::<OnePlace>(args)?.unconfirmed()?;
            Call::new(&["recovery", "create", &place], KEY_SECONDS)
        }
        "backup-key-check" => {
            let asked: KeyOf = parsed(args)?;
            let place = asked.place.to_string();
            let words = ["recovery", "check", &place, "--key-fd", "0"];
            Call::new(&words, KEY_SECONDS).input(asked.recovery_key.line())
        }
        "backup-adopt" => {
            let asked: Adopt = parsed(args)?;
            Call::new(&["adopt", "--input-fd", "0"], KEY_SECONDS).input(asked.input()?)
        }
        _ => return Err(UNSUPPORTED),
    };
    program.answer(call.secret()).await
}

/// The work that goes on after the answer, in a unit of its own.
fn long(operation: &str, args: Value) -> Result<Long> {
    Ok(match operation {
        "backup-run" => {
            let asked: Run = parsed(args)?;
            let place = asked.place.to_string();
            Long::new(&["run", asked.thing.as_str(), "--place", &place])
        }
        "backup-run-all" => {
            let place = parsed::<OnePlace>(args)?.unconfirmed()?;
            Long::new(&["run", "--all", "--place", &place])
        }
        "backup-restore" => {
            let asked: CopyThing = parsed(args)?;
            let work = Long::new(&["restore", asked.copy.as_str(), asked.thing.as_str()]);
            match &asked.path {
                Some(path) => work.and(&["--path", path.as_str()]),
                None => work,
            }
        }
        "backup-test" => {
            let place = parsed::<OnePlace>(args)?.unconfirmed()?;
            Long::new(&["test", "--place", &place])
        }
        "backup-cleanup-agree" => {
            let place = confirmed_place(args)?;
            Long::new(&["cleanup", "--place", &place, "--agree"])
        }
        _ => return Err(UNSUPPORTED),
    })
}

fn confirmed_place(args: Value) -> Result<String> {
    parsed::<OnePlace>(args)?.confirmed()
}

fn newest(mut value: Value) -> Result<Value> {
    let copies = value["copies"].as_array_mut().ok_or(program::UNKNOWN)?;
    let more = copies.len().saturating_sub(MOST_COPIES);
    copies.truncate(MOST_COPIES);
    value["more"] = json!(more);
    Ok(value)
}

fn page(value: Value) -> Result<Value> {
    match value["entries"].as_array() {
        Some(entries) if entries.len() <= MOST_FILES => Ok(value),
        _ => Err(program::UNKNOWN),
    }
}

const UNSUPPORTED: Error = Error::Refused("Unsupported backup operation.");
