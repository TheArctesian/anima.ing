use agent_threads::offer::{Answer, Request};
use serde::{Deserialize, Serialize};

use super::Cause;

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Prompt,
    Answer,
    Stop,
}

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Target {
    Interrupt { process: String, turn: String },
    End { process: String },
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Offer {
    pub process: String,
    pub revision: u64,
    pub actions: Vec<Action>,
    pub stop_targets: Vec<Target>,
    pub requests: Vec<Request>,
}

impl Offer {
    pub(in crate::remote_code) fn answer(
        &self,
        (process, revision, request): (&str, u64, &str),
        answer: &Answer,
    ) -> Result<(), Cause> {
        if self.process != process
            || self.revision != revision
            || !(1..(1 << 53)).contains(&revision)
        {
            return Err(Cause::RequestExpired);
        }
        if !self.actions.contains(&Action::Answer) {
            return Err(Cause::RequestResolved);
        }
        let mut matches = self
            .requests
            .iter()
            .filter(|offered| offered.id() == request);
        let offered = matches.next().ok_or(Cause::RequestResolved)?;
        if matches.next().is_some() || !offered.accepts(answer) {
            return Err(Cause::InvalidAnswer);
        }
        Ok(())
    }
}
