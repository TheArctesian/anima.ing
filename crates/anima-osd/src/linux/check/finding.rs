use serde::Serialize;
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    Ok,
    Problem,
    CouldNotCheck,
}

/// The judgement of one check: a state and one line that says why and, for a problem, what to do.
#[derive(Debug)]
pub struct Finding {
    pub state: State,
    pub reason: Cow<'static, str>,
}

impl Finding {
    pub fn ok(reason: impl Into<Cow<'static, str>>) -> Self {
        Self::new(State::Ok, reason)
    }

    pub fn problem(reason: impl Into<Cow<'static, str>>) -> Self {
        Self::new(State::Problem, reason)
    }

    pub fn unchecked(reason: impl Into<Cow<'static, str>>) -> Self {
        Self::new(State::CouldNotCheck, reason)
    }

    fn new(state: State, reason: impl Into<Cow<'static, str>>) -> Self {
        Self {
            state,
            reason: reason.into(),
        }
    }
}

pub const GIB: u64 = 1024 * 1024 * 1024;

/// A size in GiB with one decimal, rounded down.
pub fn gibibytes(bytes: u64) -> String {
    let tenths = u128::from(bytes) * 10 / u128::from(GIB);
    format!("{}.{} GiB", tenths / 10, tenths % 10)
}
