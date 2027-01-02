//! The daily run: one request for each folder, so that a person's change never waits for all.
#[cfg(test)]
mod tests;

use crate::{Error, Request, Result, record::notes::Why};
use serde_json::{Value, json};
use std::time::Duration;
use uuid::Uuid;

/// Waits shared by all folders: half an hour in one run.
const WAITS: u32 = 60;
const WAIT: Duration = Duration::from_secs(30);
/// How long one run waits for the space of deleted points. The next run goes on.
const CLEARING: Duration = Duration::from_mins(30);

/// Do the daily work of each folder. `wait` passes time before a refused request goes again. The
/// result lists the folders whose work failed.
///
/// # Errors
/// The broker did not list the folders.
pub fn run(
    ask: impl FnMut(&Request) -> Result<Value>,
    wait: impl FnMut(Duration),
) -> Result<Vec<Value>> {
    let mut patient = Patient::new(ask, wait);
    let mut due = patient.folders()?;
    // The oldest points go before new ones come. What stops this also stops the folders below.
    let _ = patient.make_room();
    let mut failed = Vec::new();
    loop {
        // A folder that waits holds back no other one.
        let mut waiting = Vec::new();
        for id in due {
            match patient.once(&Request::Daily { id }) {
                Ok(_) => {
                    // The next folder removes nothing before the space of this one is back.
                    let _ = patient.make_room();
                }
                // The days of the folder in Removed are over, and it is erased. The broker itself asks
                // the program that shares folders again.
                Err(refusal) if refusal.code == "still_shared" => {
                    let _ = patient.make_room();
                }
                // Someone erased the folder since the list, so there is no work left.
                Err(refusal) if refusal.code == "not_found" => (),
                Err(refusal) if refusal.passes => waiting.push((id, refusal)),
                Err(refusal) => failed.push((id, refusal)),
            }
        }
        if waiting.is_empty() {
            break;
        }
        if !patient.pause() {
            failed.extend(waiting);
            break;
        }
        due = waiting.into_iter().map(|(id, _)| id).collect();
    }
    for (id, refusal) in &failed {
        let code = serde_json::from_value(refusal.code.clone()).unwrap_or(Why::Failed);
        // The result below tells the same, so a broker that does not answer hides nothing.
        let _ = patient.once(&Request::NoteMissed { id: *id, code });
    }
    let failed = failed.into_iter();
    let failed = failed.map(|(id, refusal)| json!({ "id": id, "code": refusal.code }));
    Ok(failed.collect())
}

/// Remove daily points, one after the other, until enough space is free or no more should go. The
/// result is the last step, or the code of what holds this back until the next run.
///
/// # Errors
/// The broker refused for a reason that does not pass.
pub fn make_room(
    ask: impl FnMut(&Request) -> Result<Value>,
    wait: impl FnMut(Duration),
) -> Result<Value> {
    match Patient::new(ask, wait).make_room() {
        Ok(step) => Ok(step),
        Err(refusal) if refusal.passes => Ok(refusal.code),
        Err(_) => Err(Error::BadRequest("The server could not make room.")),
    }
}

struct Patient<A, W> {
    ask: A,
    wait: W,
    waits: u32,
    clearing: Duration,
}

struct Refusal {
    code: Value,
    /// It goes away by waiting.
    passes: bool,
}

impl<A: FnMut(&Request) -> Result<Value>, W: FnMut(Duration)> Patient<A, W> {
    fn new(ask: A, wait: W) -> Self {
        Self {
            ask,
            wait,
            waits: WAITS,
            clearing: CLEARING,
        }
    }

    fn folders(&mut self) -> Result<Vec<Uuid>> {
        let listed = loop {
            match self.once(&Request::List {}) {
                Ok(listed) => break listed,
                Err(refusal) if refusal.passes && self.pause() => (),
                Err(_) => {
                    return Err(Error::BadRequest("The broker did not list the folders."));
                }
            }
        };
        let folders = listed["folders"].as_array();
        let folders = folders.ok_or(Error::BadRequest("The broker did not list the folders."))?;
        let id = |folder: &Value| Uuid::parse_str(folder["id"].as_str()?).ok();
        let ids: Option<Vec<_>> = folders.iter().map(id).collect();
        ids.ok_or(Error::BadRequest(
            "The broker listed a folder with no name.",
        ))
    }

    fn once(&mut self, request: &Request) -> std::result::Result<Value, Refusal> {
        const PASSING: [&str; 4] = ["busy", "clock_not_set", "unfinished", "copying"];
        match (self.ask)(request) {
            Ok(mut reply) if reply["ok"] == true => Ok(reply["data"].take()),
            Ok(mut reply) => {
                let code = reply["error"]["code"].take();
                let passes = code.as_str().is_some_and(|code| PASSING.contains(&code));
                Err(Refusal { code, passes })
            }
            Err(error) => Err(Refusal {
                code: error.code().into(),
                // The broker starts again.
                passes: matches!(error, Error::Io(_) | Error::NotRunning),
            }),
        }
    }

    /// False when this run waited long enough.
    fn pause(&mut self) -> bool {
        if self.waits == 0 {
            return false;
        }
        self.waits -= 1;
        (self.wait)(WAIT);
        true
    }

    fn make_room(&mut self) -> std::result::Result<Value, Refusal> {
        const FIRST: Duration = Duration::from_secs(1);
        let mut pause = FIRST;
        loop {
            let step = self.once(&Request::MakeRoom {})?["step"].take();
            match step.as_str() {
                Some("removed") => pause = FIRST,
                Some("waiting") => (),
                _ => return Ok(step),
            }
            let Some(left) = self.clearing.checked_sub(pause) else {
                return Ok(step);
            };
            self.clearing = left;
            (self.wait)(pause);
            pause = (pause * 2).min(WAIT);
        }
    }
}
