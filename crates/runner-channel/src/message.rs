//! The messages of the channel (K12 Section 5), parsed as hostile input (K12 Section 4.3).
//!
//! A frame is one JSON object with the member `type`. [`decode_from_hub`] and
//! [`decode_from_runner`] read the type first, refuse a frame over the limit of its type before
//! they parse the rest, then parse the members of that type and check each value. Unknown members
//! of a known type are ignored (K12 Section 11); a duplicate member, an unknown type, a wrong
//! base64 or a value out of range is [`Malformed`]. A [`Malformed`] never holds a byte of the
//! frame: the parser's own error text can quote the input, so it is dropped.

mod checks;
pub mod from_hub;
pub mod from_runner;
pub mod login;
mod values;

use std::fmt;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use zeroize::Zeroizing;

pub use self::{
    from_hub::FromHub,
    from_runner::FromRunner,
    values::{
        Cleaned, Code, Egress, InstallOutcome, Limits, Program, ProgramVersion, RefreshOutcome,
        RunKind, RunState, StopReason, Version,
    },
};

const KIB: usize = 1024;
const SMALL: usize = KIB;
const PING: usize = 64;

/// Why a frame is not a message of this protocol. The channel closes with the cause `malformed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Malformed {
    #[error("the frame is not one JSON object with a type")]
    NotAnObject,
    #[error("the type of the frame is not one of this protocol")]
    UnknownType,
    #[error("the frame is larger than the limit of its type")]
    TooLarge,
    #[error("a member of the frame is missing, of a wrong form or out of range")]
    Value,
}

#[derive(Deserialize)]
struct Kind {
    #[serde(rename = "type")]
    kind: String,
}

fn kind_of(frame: &[u8]) -> Result<String, Malformed> {
    serde_json::from_slice::<Kind>(frame)
        .map(|kind| kind.kind)
        .map_err(|_| Malformed::NotAnObject)
}

fn parse<T: DeserializeOwned>(frame: &[u8]) -> Result<T, Malformed> {
    serde_json::from_slice(frame).map_err(|_| Malformed::Value)
}

/// The limit of each type from the hub (K12 Section 5.1); `None` for an unknown type.
fn hub_limit(kind: &str) -> Option<usize> {
    Some(match kind {
        "hello" | "welcome" | "install" | "stop" | "forgetSignIn" | "ack" | "refreshAck"
        | "login" | "loginCancel" => SMALL,
        "loginReply" => 2 * KIB,
        "start" => 512 * KIB,
        "command" => 128 * KIB,
        "ping" | "pong" => PING,
        _ => return None,
    })
}

/// The limit of each type from the runner (K12 Section 5.2); `None` for an unknown type.
fn runner_limit(kind: &str) -> Option<usize> {
    Some(match kind {
        "hello" | "state" | "commandResult" | "ended" => SMALL,
        "installed" | "loginStep" => 4 * KIB,
        "ready" | "offer" => 64 * KIB,
        "events" => 512 * KIB,
        "refresh" | "loginDone" => 96 * KIB,
        "ping" | "pong" => PING,
        _ => return None,
    })
}

fn sized(frame: &[u8], limit: Option<usize>) -> Result<(), Malformed> {
    match limit {
        None => Err(Malformed::UnknownType),
        Some(limit) if frame.len() > limit => Err(Malformed::TooLarge),
        Some(_) => Ok(()),
    }
}

/// Parses one frame from the hub.
///
/// # Errors
/// [`Malformed`]; the runner closes the channel.
pub fn decode_from_hub(frame: &[u8]) -> Result<FromHub, Malformed> {
    let kind = kind_of(frame)?;
    sized(frame, hub_limit(&kind))?;
    let message = match kind.as_str() {
        "hello" => FromHub::Hello(parse(frame)?),
        "welcome" => FromHub::Welcome(parse(frame)?),
        "install" => FromHub::Install(parse(frame)?),
        "start" => FromHub::Start(Box::new(parse(frame)?)),
        "command" => FromHub::Command(from_hub::command(frame)?),
        "stop" => FromHub::Stop(parse(frame)?),
        "forgetSignIn" => FromHub::ForgetSignIn(parse(frame)?),
        "ack" => FromHub::Ack(parse(frame)?),
        "refreshAck" => FromHub::RefreshAck(parse(frame)?),
        "login" => FromHub::Login(parse(frame)?),
        "loginReply" => FromHub::LoginReply(parse(frame)?),
        "loginCancel" => FromHub::LoginCancel(parse(frame)?),
        "ping" => FromHub::Ping,
        "pong" => FromHub::Pong,
        _ => return Err(Malformed::UnknownType),
    };
    checks::from_hub(&message)
        .then_some(message)
        .ok_or(Malformed::Value)
}

/// Parses one frame from the runner.
///
/// # Errors
/// [`Malformed`]; the hub closes the channel.
pub fn decode_from_runner(frame: &[u8]) -> Result<FromRunner, Malformed> {
    let kind = kind_of(frame)?;
    sized(frame, runner_limit(&kind))?;
    let message = match kind.as_str() {
        "hello" => FromRunner::Hello(parse(frame)?),
        "ready" => FromRunner::Ready(Box::new(parse(frame)?)),
        "installed" => FromRunner::Installed(parse(frame)?),
        "state" => FromRunner::State(parse(frame)?),
        "events" => FromRunner::Events(parse(frame)?),
        "offer" => FromRunner::Offer(parse(frame)?),
        "commandResult" => FromRunner::CommandResult(parse(frame)?),
        "refresh" => FromRunner::Refresh(parse(frame)?),
        "ended" => FromRunner::Ended(parse(frame)?),
        "loginStep" => FromRunner::LoginStep(parse(frame)?),
        "loginDone" => FromRunner::LoginDone(parse(frame)?),
        "ping" => FromRunner::Ping,
        "pong" => FromRunner::Pong,
        _ => return Err(Malformed::UnknownType),
    };
    checks::from_runner(&message)
        .then_some(message)
        .ok_or(Malformed::Value)
}

fn encode(message: &impl Serialize, limit: usize) -> Result<Zeroizing<Vec<u8>>, Malformed> {
    // One buffer of the full limit, so the bytes of a secret are never left in a buffer that
    // grew and was freed unwiped.
    let mut buffer = Zeroizing::new(Vec::with_capacity(limit));
    serde_json::to_writer(&mut *buffer, message).map_err(|_| Malformed::Value)?;
    if buffer.len() > limit {
        return Err(Malformed::TooLarge);
    }
    Ok(buffer)
}

impl FromHub {
    /// The type of the message on the wire; the one word that a log may hold of it.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Hello(_) => "hello",
            Self::Welcome(_) => "welcome",
            Self::Install(_) => "install",
            Self::Start(_) => "start",
            Self::Command(_) => "command",
            Self::Stop(_) => "stop",
            Self::ForgetSignIn(_) => "forgetSignIn",
            Self::Ack(_) => "ack",
            Self::RefreshAck(_) => "refreshAck",
            Self::Login(_) => "login",
            Self::LoginReply(_) => "loginReply",
            Self::LoginCancel(_) => "loginCancel",
            Self::Ping => "ping",
            Self::Pong => "pong",
        }
    }

    /// The frame of the message, wiped on drop.
    ///
    /// # Errors
    /// [`Malformed::TooLarge`] when it is over the limit of its type.
    pub fn encode(&self) -> Result<Zeroizing<Vec<u8>>, Malformed> {
        encode(self, hub_limit(self.kind()).unwrap_or(PING))
    }
}

impl FromRunner {
    /// The type of the message on the wire; the one word that a log may hold of it.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Hello(_) => "hello",
            Self::Ready(_) => "ready",
            Self::Installed(_) => "installed",
            Self::State(_) => "state",
            Self::Events(_) => "events",
            Self::Offer(_) => "offer",
            Self::CommandResult(_) => "commandResult",
            Self::Refresh(_) => "refresh",
            Self::Ended(_) => "ended",
            Self::LoginStep(_) => "loginStep",
            Self::LoginDone(_) => "loginDone",
            Self::Ping => "ping",
            Self::Pong => "pong",
        }
    }

    /// The frame of the message, wiped on drop.
    ///
    /// # Errors
    /// [`Malformed::TooLarge`] when it is over the limit of its type.
    pub fn encode(&self) -> Result<Zeroizing<Vec<u8>>, Malformed> {
        encode(self, runner_limit(self.kind()).unwrap_or(PING))
    }
}

impl fmt::Debug for FromHub {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FromHub")
            .field("type", &self.kind())
            .field("run", &self.run())
            .finish()
    }
}

impl fmt::Debug for FromRunner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FromRunner")
            .field("type", &self.kind())
            .field("run", &self.run())
            .finish()
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod check_tests;
#[cfg(test)]
mod command_tests;
