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
    owner::{Nothing, Owner, input, listed, member_or_null, or_null, parsed},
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
    refusal,
    absent: "This version of Anima OS cannot bring files over.",
};

/// Every job, for the page, for Home and for the list of long work. `seconds` is the most that it
/// may take.
pub async fn status(owner: &Owner<'_>, seconds: u64) -> Result<Value> {
    let answer = owner.ask("status", b"{}", seconds).await?;
    let mut answer = listed(answer, "jobs", MOST_ROWS)?;
    for job in answer["jobs"].as_array_mut().into_iter().flatten() {
        in_our_words(job);
        if let Some(check) = job.get_mut("check") {
            words::explain(check);
        }
        member_or_null(job, "changed");
    }
    or_null(&mut answer["jobs"], "skipped");
    Ok(answer)
}

/// The text of the program for a job that failed can quote a name, so ours takes its place.
fn in_our_words(job: &mut Value) {
    if let Some(error) = job.get_mut("error").filter(|error| !error.is_null()) {
        let words = refusal(error["code"].as_str().unwrap_or_default());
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
    let seconds = match operation {
        "bring-sources" | "bring-probe" | "bring-browse" => READ_SECONDS,
        _ => CHANGE_SECONDS,
    };
    let mut answer = owner.ask(word, &asked, seconds).await?;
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
        return Err(Error::Refused(refusal("too_many")));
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

fn refusal(code: &str) -> &'static str {
    match code {
        "not_private" => {
            "This address is not on your home network. Enter the address that the old server has at home."
        }
        "no_answer" => {
            "The old server does not answer. Check that it is on, and that the address is correct."
        }
        "sign_in_refused" => "The old server did not accept this name and password.",
        "old_protocol" => {
            "The old server is too old for a safe connection. Connect its drive to this server instead."
        }
        "not_found" => "This is no longer there. Refresh the page.",
        "name_taken" => "Something in the folder already has this name.",
        "no_space" => "There is not enough space in the folder.",
        "source_changed" => {
            "The files changed after the check. Start again, so that they are checked again."
        }
        "source_gone" => "The drive or the old server is not connected any more.",
        "busy" => "The server is busy with other work. Wait for it to finish, and try again.",
        "bad_path" => {
            "This choice cannot be used. A name may be too long, two folders may have the same name, or one may be inside another."
        }
        "not_ready" => "This work cannot do that now. Refresh the page.",
        "too_many" => {
            "This is too much for one time. Choose at most 100 folders, or finish the other work first."
        }
        "bad_checksum" => {
            "The drive of this server gave back other bytes than it got. Check the drive."
        }
        "bad_request" => "The server did not accept this request. Refresh the page and try again.",
        _ => "The server could not finish this. Refresh the page and look before you try again.",
    }
}
