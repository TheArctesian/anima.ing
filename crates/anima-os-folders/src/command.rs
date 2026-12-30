//! The words of the command line.
pub mod daily;
#[cfg(test)]
mod tests;

use crate::{
    Error, Request, Result,
    record::{Right, Who},
    request::MAX_REQUEST,
};
use std::io::Read;
use uuid::Uuid;

pub const USAGE: &str = "anima-os-folders broker | list | check | daily | show ID
  | request (one JSON request on standard input)
  | create --name NAME --limit BYTES | rename ID NAME | set-limit ID BYTES
  | access set ID app:APP|person:PERSON read|write|none
  | remove ID --confirm NAME | undelete ID | purge ID --confirm NAME
  | restore-point add ID | restore-point add ID --temporary POINT | restore-point list ID
  | restore-point remove ID POINT --confirm NAME | restore-point restore ID POINT --name NAME";

/// One request as JSON, for a caller whose names must not be words of a command line.
///
/// # Errors
/// The input is too long, or it is not a request.
pub fn read(input: impl Read) -> Result<Request> {
    let mut bytes = Vec::new();
    input.take(MAX_REQUEST).read_to_end(&mut bytes)?;
    if bytes.len() as u64 == MAX_REQUEST {
        return Err(Error::BadRequest("The request is too long."));
    }
    Ok(serde_json::from_slice(&bytes)?)
}

/// # Errors
/// The words are not a command, or a value in them is not valid.
pub fn parse(words: &[&str]) -> Result<Request> {
    let text = |text: &str| text.to_owned();
    Ok(match words {
        ["list"] => Request::List {},
        ["check"] => Request::Check {},
        ["show", folder] => Request::Show { id: id(folder)? },
        ["create", "--name", name, "--limit", limit] => Request::Create {
            name: text(name),
            limit_bytes: bytes(limit)?,
        },
        ["rename", folder, name] => Request::Rename {
            id: id(folder)?,
            name: text(name),
        },
        ["set-limit", folder, limit] => Request::SetLimit {
            id: id(folder)?,
            limit_bytes: bytes(limit)?,
        },
        ["access", "set", folder, who, right] => Request::SetAccess {
            id: id(folder)?,
            who: principal(who)?,
            right: access(right)?,
        },
        ["remove", folder, "--confirm", name] => Request::Remove {
            id: id(folder)?,
            confirm: text(name),
        },
        ["undelete", folder] => Request::Undelete { id: id(folder)? },
        ["purge", folder, "--confirm", name] => Request::Purge {
            id: id(folder)?,
            confirm: text(name),
        },
        ["restore-point", rest @ ..] => restore_point(rest)?,
        _ => return Err(Error::BadRequest(USAGE)),
    })
}

fn restore_point(words: &[&str]) -> Result<Request> {
    Ok(match words {
        ["add", folder] => Request::AddPoint { id: id(folder)? },
        ["add", folder, "--temporary", point] => Request::AddTemporaryPoint {
            id: id(folder)?,
            point: id(point)?,
        },
        ["list", folder] => Request::ListPoints { id: id(folder)? },
        ["remove", folder, point, "--confirm", name] => Request::RemovePoint {
            id: id(folder)?,
            point: id(point)?,
            confirm: (*name).to_owned(),
        },
        ["restore", folder, point, "--name", name] => Request::RestorePoint {
            id: id(folder)?,
            point: id(point)?,
            name: (*name).to_owned(),
        },
        _ => return Err(Error::BadRequest(USAGE)),
    })
}

fn id(word: &str) -> Result<Uuid> {
    Uuid::parse_str(word).map_err(|_| Error::NotFound)
}

fn bytes(word: &str) -> Result<u64> {
    word.parse()
        .map_err(|_| Error::BadRequest("Give the limit in bytes."))
}

fn principal(word: &str) -> Result<Who> {
    match word.split_once(':') {
        Some(("app", app)) => Ok(Who::App(app.to_owned())),
        Some(("person", person)) => Ok(Who::Person(person.to_owned())),
        _ => Err(Error::BadRequest(USAGE)),
    }
}

fn access(word: &str) -> Result<Option<Right>> {
    match word {
        "read" => Ok(Some(Right::Read)),
        "write" => Ok(Some(Right::Write)),
        "none" => Ok(None),
        _ => Err(Error::BadRequest(USAGE)),
    }
}
