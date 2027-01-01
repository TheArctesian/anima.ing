//! The one driver of the agent programs that speak the Agent Client Protocol (ACP) on their
//! standard input and output (R-694, TH119). What differs between two programs is in their
//! [`AcpAgent`]; the exchange, the reading of the lines and the answers are the same for each.
//!
//! The driver offers no client method (`clientCapabilities` is empty): a program that asks for
//! one, for example to write a file, stops its turn (THR-046).

mod copilot;
mod grok;
mod input;
mod output;
mod permission;

pub use copilot::COPILOT;
pub use grok::GROK;
pub use input::{Setting, Setup};

use serde_json::{Value, json};

use super::{DriveEvent, Mode};

/// How a program takes the mode of a thread.
#[derive(Clone, Debug, PartialEq)]
pub enum ModeCall {
    /// In the `_meta` of `session/new`.
    Meta(Value),
    /// With an option of the session, which the program confirms. Each option in `with` must
    /// have its value too, or the thread does not run in that mode.
    Option {
        id: &'static str,
        value: &'static str,
        with: &'static [(&'static str, &'static str)],
    },
}

/// The files of a repository whose hooks a program runs with no question.
#[derive(Clone, Copy, Debug)]
pub struct HookFiles {
    /// Each `.json` file in this folder, or below it, holds hooks.
    pub folder: &'static str,
    /// Settings that can name hooks, or a plugin that has hooks.
    pub settings: &'static [&'static str],
}

/// One agent program that speaks ACP: how it starts, which modes it can hold and how it names
/// what ACP leaves open.
#[derive(Debug)]
pub struct AcpAgent {
    /// The name for the person.
    pub name: &'static str,
    /// The first part of each request ID. The record of a thread keeps these IDs, so it must not
    /// change.
    key: &'static str,
    /// The arguments that make the program speak ACP: a closed list (THR-040).
    pub args: &'static [&'static str],
    /// How the program takes a mode; `None` for a mode that the program cannot hold, which is
    /// refused and never widened (TH119).
    mode: fn(Mode) -> Option<ModeCall>,
    /// The files with which a repository can answer for the person. Only Full access starts where
    /// one of them is (THR-357).
    pub hooks: Option<HookFiles>,
    /// Whether the program gets the variable of this name.
    pub takes: fn(&str) -> bool,
    /// The text that goes before a prompt which the program could read as a command of its own.
    lead: Option<&'static str>,
    /// The argument with which the program signs a person in, when a record names it.
    pub signs_in: Option<&'static str>,
    /// The `configId` of the model and of the effort on `session/set_config_option`.
    model_option: &'static str,
    effort_option: &'static str,
    /// The models in an answer of the start, when the program names them there.
    models: fn(&Value) -> Option<DriveEvent>,
    /// The program names its models in the answer to `session/new`, not to `initialize`.
    pub models_in_session: bool,
    /// What the person reads when a running thread cannot take a different mode or speed.
    pub fixed: &'static str,
    /// What the person reads when they ask the runner to compact a thread.
    pub compacts: &'static str,
}

impl AcpAgent {
    /// Whether a thread of this program can run in `mode`.
    #[must_use]
    pub fn holds(&self, mode: Mode) -> bool {
        (self.mode)(mode).is_some()
    }

    /// The models in the `result` of the answer to `initialize` or to `session/new`.
    #[must_use]
    pub fn models(&self, answer: &Value) -> Option<DriveEvent> {
        (self.models)(answer)
    }

    /// Whether `options`, the settings of a session as the program gives them, still hold `mode`.
    /// A setting that is not there does not hold it.
    #[must_use]
    pub fn keeps(&self, options: &Value, mode: Mode) -> bool {
        match (self.mode)(mode) {
            None => false,
            Some(ModeCall::Meta(_)) => true,
            Some(ModeCall::Option { id, value, with }) => std::iter::once(&(id, value))
                .chain(with)
                .all(|(id, value)| {
                    options.as_array().is_some_and(|options| {
                        let mut named = options.iter().filter(|option| option["id"] == *id);
                        named
                            .next()
                            .is_some_and(|option| option["currentValue"] == *value)
                            && named.next().is_none()
                    })
                }),
        }
    }
}

fn call(id: &str, method: &str, params: &Value) -> String {
    json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params}).to_string()
}

#[cfg(test)]
mod tests;
