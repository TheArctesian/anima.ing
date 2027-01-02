//! Why the runner ends a session of an ACP program, in words for the person.

use agent_threads::drive::acp::Setup;
use agent_threads::drive::{DriveEvent, Prompt};
use serde_json::Value;

use super::Acp;

impl Acp {
    /// Why the thread cannot go on after this line: nobody is signed in, or the permissions of the
    /// session are not those of the thread any more.
    pub(super) fn stopped(&mut self, value: &Value) -> Option<String> {
        let update = &value["params"]["update"];
        if value["id"].as_str() == Some(self.agent.setup_id(Setup::Session).as_str())
            && (self.agent.signed_out)(&value["error"])
        {
            self.signed_out = true;
            return self.nobody_signed_in();
        }
        // The settings are in an update of the program and in its answer to each change.
        let options = update
            .get("configOptions")
            .or_else(|| value["result"].get("configOptions"))?;
        (self.saved.steady && !self.agent.keeps(options, self.row.mode)).then(|| self.mode_lost())
    }

    pub(super) fn mode_lost(&self) -> String {
        format!(
            "{} did not keep the permissions of this thread, so Anima stopped it.",
            self.agent.name
        )
    }

    /// Why the program ended, when nobody is signed in to it.
    pub fn nobody_signed_in(&self) -> Option<String> {
        (self.signed_out).then(|| format!("{} is not signed in on this computer.", self.agent.name))
    }

    /// The first prompt, when it did not go because nobody is signed in.
    pub fn unsent(&self) -> Option<&Prompt> {
        self.first.as_ref().filter(|_| self.signed_out)
    }

    pub fn sent_elsewhere(&mut self) {
        self.first = None;
    }

    pub(super) fn fails(&mut self, text: String) -> Vec<DriveEvent> {
        self.failed = true;
        if !self.signed_out {
            self.first = None;
        }
        vec![DriveEvent::Notice { text }]
    }
}
