//! One request to a program that owns a part of this server: JSON on its standard input, and one
//! versioned answer. What a person typed is in no argument, and no text of the program is shown.
pub mod secret;

use super::{Error, Result, command};
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned, de::Error as _};
use serde_json::Value;
use std::io;
use zeroize::Zeroizing;

const MOST_PATH: usize = 4_096;
/// A name of a file has at most 255 bytes, and one of a folder 64 characters.
const MOST_TYPED: usize = 256;
const MOST_AFTER: usize = 512;
/// More than a whole frame of the console, so that no text moves to a larger buffer and leaves a
/// copy behind.
const MOST_INPUT: usize = 128 * 1_024;

pub struct Owner<'a> {
    pub program: &'a str,
    /// Our own sentence for an operation of the console and a code of the program, and a general
    /// one for a code that is new.
    pub refusal: fn(&str, &str) -> &'static str,
    /// What a system without the program says.
    pub absent: &'static str,
}

/// The most seconds that the program may take.
#[derive(Clone, Copy)]
pub enum Limit {
    Read(u64),
    /// The program can go on with a change after nobody waits for its answer any more.
    Change(u64),
}

impl Limit {
    const fn seconds(self) -> u64 {
        match self {
            Self::Read(seconds) | Self::Change(seconds) => seconds,
        }
    }

    fn told(self, error: Error) -> Error {
        match (self, error) {
            (Self::Change(_), Error::TimedOut) => LATE,
            (_, error) => error,
        }
    }
}

/// What the console asks of a program.
pub struct Ask<'a> {
    /// The operation of the console, for the words of a refusal.
    pub operation: &'a str,
    /// The one argument of the program.
    pub word: &'a str,
    pub input: &'a [u8],
    pub limit: Limit,
}

impl Owner<'_> {
    /// The `data` of the one answer.
    pub async fn ask(&self, ask: Ask<'_>) -> Result<Value> {
        let operation = ask.operation;
        let answer = self.answer(ask).await?;
        answer.map_err(|code| self.refused(operation, &code))
    }

    pub fn refused(&self, operation: &str, code: &str) -> Error {
        Error::Refused((self.refusal)(operation, code))
    }

    /// As `ask`, with the code of a refusal for a caller that can still do something about it.
    pub async fn answer(&self, ask: Ask<'_>) -> Result<std::result::Result<Value, String>> {
        let seconds = ask.limit.seconds();
        let mut reply = command::json_answer(self.program, &[ask.word], Some(ask.input), seconds)
            .await
            .map_err(|error| ask.limit.told(error))?;
        if reply["version"] != 1 {
            return Err(UNKNOWN);
        }
        if reply["ok"] == true && reply["data"].is_object() {
            return Ok(Ok(reply["data"].take()));
        }
        let code = reply["error"]["code"].as_str().unwrap_or_default();
        Ok(Err(code.to_owned()))
    }

    /// An older system does not have the program, and says so.
    pub fn told(&self, error: Error) -> Error {
        if absent(&error) {
            Error::Refused(self.absent)
        } else {
            error
        }
    }
}

pub const UNKNOWN: Error =
    Error::Refused("This part of the server gave an answer that this console does not know.");

pub const LATE: Error = Error::Refused(
    "This takes longer than expected and may still finish. Look at the list before you try again.",
);

pub fn absent(error: &Error) -> bool {
    matches!(error, Error::Io(cause) if cause.kind() == io::ErrorKind::NotFound)
}

/// `data`, when its `member` is a list of at most `most`.
pub fn listed(data: Value, member: &str, most: usize) -> Result<Value> {
    match data[member].as_array() {
        Some(rows) if rows.len() <= most => Ok(data),
        _ => Err(UNKNOWN),
    }
}

/// Every row has `member`. A program from before it gives null.
pub fn or_null(rows: &mut Value, member: &str) {
    for row in rows.as_array_mut().into_iter().flatten() {
        member_or_null(row, member);
    }
}

pub fn member_or_null(row: &mut Value, member: &str) {
    if let Some(members) = row.as_object_mut() {
        members.entry(member).or_insert(Value::Null);
    }
}

/// The error never says what was wrong, because a text of the decoder can quote the request.
pub fn parsed<'de, T: Deserialize<'de>>(args: &'de Value, invalid: &'static str) -> Result<T> {
    T::deserialize(args).map_err(|_| Error::Refused(invalid))
}

pub fn input(request: &impl Serialize) -> Result<Zeroizing<Vec<u8>>> {
    let mut bytes = Zeroizing::new(Vec::with_capacity(MOST_INPUT));
    serde_json::to_writer(&mut *bytes, request)?;
    Ok(bytes)
}

/// `args` as a request with the name `action`.
pub fn request_with<T: DeserializeOwned + Serialize>(
    action: &'static str,
    args: &Value,
    invalid: &'static str,
) -> Result<Zeroizing<Vec<u8>>> {
    #[derive(Serialize)]
    struct Request<T> {
        action: &'static str,
        #[serde(flatten)]
        asked: T,
    }
    let asked: T = parsed(args, invalid)?;
    input(&Request { action, asked })
}

/// `{}`, for a request without arguments.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Nothing {}

/// `confirmed: true`, and nothing else.
#[derive(Deserialize)]
#[serde(try_from = "bool")]
pub struct Agreed;

impl TryFrom<bool> for Agreed {
    type Error = &'static str;

    fn try_from(agreed: bool) -> std::result::Result<Self, Self::Error> {
        agreed.then_some(Self).ok_or("not confirmed")
    }
}

/// Text that `accepts` allows, for a field of a request.
pub fn checked<'de, D: Deserializer<'de>>(
    from: D,
    accepts: fn(&str) -> bool,
) -> std::result::Result<String, D::Error> {
    let text = String::deserialize(from)?;
    if accepts(&text) {
        Ok(text)
    } else {
        Err(D::Error::custom("invalid text"))
    }
}

/// A path below the top of what the request names. Only its owner can say what is there.
pub fn path<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<String, D::Error> {
    checked(from, |text| {
        text.len() <= MOST_PATH
            && !text.contains('\0')
            && !text.split('/').any(|part| part == ".." || part == ".")
    })
}

/// The name that a person types to confirm. The owner compares it.
pub fn typed<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<String, D::Error> {
    checked(from, |text| {
        (1..=MOST_TYPED).contains(&text.len()) && !text.contains('\0')
    })
}

/// The `next` of the page before, which only the owner understands.
pub fn after<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<Option<String>, D::Error> {
    let text = Option::<String>::deserialize(from)?;
    let accepted = |text: &str| text.len() <= MOST_AFTER && !text.contains('\0');
    if text.as_deref().is_none_or(accepted) {
        Ok(text)
    } else {
        Err(D::Error::custom("invalid text"))
    }
}

#[cfg(test)]
pub mod fake;
