//! The daily run: one request for each folder, so that a person's change never waits for all.
#[cfg(test)]
mod tests;

use crate::{Error, Request, Result};
use serde_json::{Value, json};
use uuid::Uuid;

/// Waits of half a minute, shared by all folders: half an hour in one run.
const WAITS: u32 = 60;

/// Do the daily work of each folder. `wait` passes time before a refused request goes again. The
/// result lists the folders whose work failed.
///
/// # Errors
/// The broker did not list the folders.
pub fn run(ask: impl FnMut(&Request) -> Result<Value>, wait: impl FnMut()) -> Result<Vec<Value>> {
    let mut patient = Patient {
        ask,
        wait,
        left: WAITS,
    };
    let listed = patient.ask(&Request::List {})?;
    let folders = listed["data"]["folders"].as_array();
    let folders = folders.ok_or(Error::BadRequest("The broker did not list the folders."))?;
    let mut failed = Vec::new();
    for folder in folders {
        let id = folder["id"]
            .as_str()
            .and_then(|id| Uuid::parse_str(id).ok());
        let id = id.ok_or(Error::BadRequest(
            "The broker listed a folder with no name.",
        ))?;
        let code = match patient.ask(&Request::Daily { id }) {
            Ok(reply) if reply["ok"] == true => continue,
            Ok(reply) => reply["error"]["code"].clone(),
            Err(error) => error.code().into(),
        };
        failed.push(json!({ "id": id, "code": code }));
    }
    Ok(failed)
}

struct Patient<A, W> {
    ask: A,
    wait: W,
    left: u32,
}

impl<A: FnMut(&Request) -> Result<Value>, W: FnMut()> Patient<A, W> {
    fn ask(&mut self, request: &Request) -> Result<Value> {
        loop {
            let reply = (self.ask)(request);
            let passes = match &reply {
                Ok(reply) => {
                    let code = reply["error"]["code"].as_str();
                    code.is_some_and(|code| ["busy", "clock_not_set", "unfinished"].contains(&code))
                }
                // The broker starts again.
                Err(error) => matches!(error, Error::Io(_) | Error::NotRunning),
            };
            if !passes || self.left == 0 {
                return reply;
            }
            self.left -= 1;
            (self.wait)();
        }
    }
}
