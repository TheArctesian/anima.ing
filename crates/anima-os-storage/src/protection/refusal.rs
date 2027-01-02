//! Why a request to change the drives did not go on, with the exit code that says so.
use std::process::ExitCode;

use serde_json::json;

/// A stable code for a program and one plain sentence for a person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub message: &'static str,
}

impl Refusal {
    pub const fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }
}

#[derive(Debug)]
pub enum Error {
    /// The request itself is not valid.
    Usage(&'static str),
    Refused(Refusal),
    Busy(&'static str),
    /// The plan is too old, or what it was made for is not the same any more.
    Stale(Refusal),
    Failed(crate::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

impl<E: Into<crate::Error>> From<E> for Error {
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

impl From<Refusal> for Error {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl Error {
    /// Say what happened, for a program on standard output and for a person in the journal.
    pub fn report(&self) -> ExitCode {
        let (code, message, exit) = match self {
            Self::Usage(message) => {
                eprintln!("{message}");
                return ExitCode::from(2);
            }
            Self::Failed(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
            Self::Refused(Refusal { code, message }) => (*code, *message, 3),
            Self::Busy(message) => ("busy", *message, 4),
            Self::Stale(Refusal { code, message }) => (*code, *message, 5),
        };
        println!("{}", json!({"refused": code, "message": message}));
        ExitCode::from(exit)
    }
}
