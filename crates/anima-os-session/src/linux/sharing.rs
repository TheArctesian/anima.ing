//! The people who may open the shared folders on the home network. The sharing program does the
//! work and checks each request again.
//!
//! A password goes to the program on its standard input only. No argument, error, record or answer
//! of the session holds it, except a new one that the program suggests.
mod request;
#[cfg(test)]
mod tests;
mod words;

use super::{
    Error, Result,
    owner::{Ask, Limit, Nothing, Owner, UNKNOWN, listed, request_with, secret::Wiped},
};
use request::{AddPerson, ClearNetwork, RemovePerson, SetFolders, SetNetwork, SetPassword};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use uuid::Uuid;
use zeroize::Zeroizing;

const MOST_ROWS: usize = 1_000;

/// The list asks each router, and waits for a change that is under way.
const READ: Limit = Limit::Read(30);
/// Samba ends its connections and starts again, and the router answers.
const CHANGE: Limit = Limit::Change(90);

pub const INSTALLED: Owner<'static> = Owner {
    program: "/run/current-system/sw/bin/anima-os-sharing",
    refusal: |_, code| words::refusal(code),
    absent: "This version of Anima OS cannot share folders on the home network.",
};

pub async fn dispatch(owner: &Owner<'_>, operation: &str, args: Value) -> Result<Value> {
    let args = Wiped(args);
    let result = match operation {
        "sharing-list" => list(owner, &args.0).await,
        "sharing-suggest-password" => suggest(owner, &args.0).await,
        _ => change(owner, operation, &args.0).await,
    };
    result.map_err(|error| owner.told(error))
}

async fn list(owner: &Owner<'_>, args: &Value) -> Result<Value> {
    let mut all = read(owner, "sharing-list", &request::<Nothing>("list", args)?).await?;
    for member in ["networks", "people", "folders"] {
        all = listed(all, member, MOST_ROWS)?;
    }
    let (state, words) = state_in_words(&all["state"]);
    all["state"] = json!(state);
    all["words"] = json!(words);
    Ok(all)
}

async fn suggest(owner: &Owner<'_>, args: &Value) -> Result<Value> {
    let asked = request::<Nothing>("suggest-password", args)?;
    let answer = read(owner, "sharing-suggest-password", &asked).await?;
    if answer["password"].is_string() {
        Ok(answer)
    } else {
        Err(UNKNOWN)
    }
}

async fn read(owner: &Owner<'_>, operation: &str, input: &[u8]) -> Result<Value> {
    let ask = Ask {
        operation,
        word: "request",
        input,
        limit: READ,
    };
    owner.ask(ask).await.map_err(|error| match error {
        Error::TimedOut => Error::Refused(
            "Sharing does not answer yet. It may still be busy with a change. Try again in a moment.",
        ),
        error => error,
    })
}

async fn change(owner: &Owner<'_>, operation: &str, args: &Value) -> Result<Value> {
    let asked = match operation {
        "sharing-person-add" => request::<AddPerson>("add-person", args),
        "sharing-password-set" => request::<SetPassword>("set-password", args),
        "sharing-folders-set" => request::<SetFolders>("set-folders", args),
        "sharing-person-remove" => request::<RemovePerson>("remove-person", args),
        "sharing-network-set" => request::<SetNetwork>("set-network", args),
        "sharing-network-clear" => request::<ClearNetwork>("set-network", args),
        _ => Err(Error::Refused("Unsupported sharing operation.")),
    }?;
    let ask = Ask {
        operation,
        word: "request",
        input: &asked,
        limit: CHANGE,
    };
    Ok(saved(&owner.ask(ask).await?))
}

/// Only what is known of the answer, because the request can have held a password.
fn saved(answer: &Value) -> Value {
    let id = answer["id"].as_str().and_then(|id| id.parse::<Uuid>().ok());
    let (state, words) = state_in_words(&answer["state"]);
    json!({"id":id,"state":state,"words":words})
}

/// A state of the program, as one that this console knows, and what it means.
pub fn state_in_words(state: &Value) -> (&'static str, &'static str) {
    let state = words::known(state.as_str().unwrap_or_default());
    (state, words::state(state))
}

fn request<T: DeserializeOwned + Serialize>(
    action: &'static str,
    args: &Value,
) -> Result<Zeroizing<Vec<u8>>> {
    request_with::<T>(action, args, "Invalid sharing request.")
}
