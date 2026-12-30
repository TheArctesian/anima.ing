//! Bringing files over from a drive or an old server. The bring-over program does the work and
//! checks each request again.
//!
//! The password of the old server goes to the program on its standard input only. No argument,
//! error or record of the session holds it, and each buffer that held it is cleared.
mod request;
#[cfg(test)]
mod tests;
mod words;

use super::{
    Error, Result,
    owner::{Ask, Limit, Nothing, Owner, input, listed, member_or_null, or_null, parsed},
};
use request::{Browse, OneJob, Probe, Start};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use zeroize::{Zeroize as _, Zeroizing};

const MOST_ROWS: usize = 1_000;
const INVALID: &str = "Invalid bring-over request.";

/// A drive that sleeps, or an old server, takes some seconds to answer.
const READ_SECONDS: u64 = 30;
const CHANGE_SECONDS: u64 = 60;

pub const INSTALLED: Owner<'static> = Owner {
    program: "/run/current-system/sw/bin/anima-os-bring-over",
    refusal: |_, code| words::refusal(code),
    absent: "This version of Anima OS cannot bring files over.",
};

/// Every job, for the page, for Home and for the list of long work. `seconds` is the most that it
/// may take.
pub async fn status(owner: &Owner<'_>, seconds: u64) -> Result<Value> {
    let ask = Ask {
        operation: "bring-status",
        word: "status",
        input: b"{}",
        limit: Limit::Read(seconds),
    };
    let answer = owner.ask(ask).await?;
    let mut answer = listed(answer, "jobs", MOST_ROWS)?;
    for job in answer["jobs"].as_array_mut().into_iter().flatten() {
        in_our_words(job);
        if let Some(check) = job.get_mut("check") {
            words::explain(check);
        }
        member_or_null(job, "changed");
        member_or_null(job, "cancelling");
    }
    or_null(&mut answer["jobs"], "skipped");
    Ok(answer)
}

/// The text of the program for a job that failed can quote a name, so ours takes its place.
fn in_our_words(job: &mut Value) {
    if let Some(error) = job.get_mut("error").filter(|error| !error.is_null()) {
        let words = words::failed(error["code"].as_str().unwrap_or_default());
        *error = json!({"code":error["code"],"message":words});
    }
}

pub async fn dispatch(owner: &Owner<'_>, operation: &str, args: Value) -> Result<Value> {
    let result = asked(owner, operation, &Wiped(args).0).await;
    result.map_err(|error| owner.told(error))
}

async fn asked(owner: &Owner<'_>, operation: &str, args: &Value) -> Result<Value> {
    let (word, asked) = match operation {
        "bring-status" => {
            request::<Nothing>(args)?;
            return status(owner, READ_SECONDS).await;
        }
        "bring-sources" => ("sources", request::<Nothing>(args)?),
        "bring-probe" => ("probe", request::<Probe>(args)?),
        "bring-browse" => ("browse", request::<Browse>(args)?),
        "bring-start" => ("start", start(args)?),
        "bring-approve" => ("approve", request::<OneJob>(args)?),
        "bring-pause" => ("pause", request::<OneJob>(args)?),
        "bring-resume" => ("resume", request::<OneJob>(args)?),
        "bring-cancel" => ("cancel", request::<OneJob>(args)?),
        "bring-dismiss" => ("dismiss", request::<OneJob>(args)?),
        _ => return Err(Error::Refused("Unsupported bring-over operation.")),
    };
    let limit = match operation {
        "bring-sources" | "bring-probe" | "bring-browse" => Limit::Read(READ_SECONDS),
        _ => Limit::Change(CHANGE_SECONDS),
    };
    let ask = Ask {
        operation,
        word,
        input: &asked,
        limit,
    };
    let mut answer = owner.ask(ask).await?;
    if operation == "bring-browse" {
        member_or_null(&mut answer, "unreadable");
    }
    Ok(answer)
}

/// The page and the program use the same names, so a checked request passes as it is.
fn request<T: DeserializeOwned + Serialize>(args: &Value) -> Result<Zeroizing<Vec<u8>>> {
    input(&parsed::<T>(args, INVALID)?)
}

fn start(args: &Value) -> Result<Zeroizing<Vec<u8>>> {
    let asked: Start = parsed(args, INVALID)?;
    if asked.too_many() {
        return Err(Error::Refused(words::refusal("too_many")));
    }
    input(&asked)
}

/// A request that can hold a password. All its text is cleared at the end, also after a refusal.
struct Wiped(Value);

impl Drop for Wiped {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}

fn wipe(value: &mut Value) {
    match value {
        Value::String(text) => text.zeroize(),
        Value::Array(values) => values.iter_mut().for_each(wipe),
        Value::Object(members) => members.values_mut().for_each(wipe),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
