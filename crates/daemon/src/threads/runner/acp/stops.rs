//! Why the runner ends a session of an ACP program, in words for the person.

use std::path::Path;

use agent_threads::drive::acp::Setup;
use serde_json::Value;

use super::Acp;

/// The error of ACP for a session that needs a sign-in first.
pub const NOT_SIGNED_IN: i64 = -32000;

impl Acp {
    /// The person can have a different copy first in the terminal, or none, so the words name this one.
    pub fn starts_from(&mut self, copy: &Path) {
        self.named = crate::units::root_shell::quoted(&copy.to_string_lossy());
    }

    /// Why the thread cannot go on after this line: nobody is signed in, or the permissions of the
    /// session are not those of the thread any more.
    pub(super) fn stopped(&self, value: &Value) -> Option<String> {
        let update = &value["params"]["update"];
        if value["id"].as_str() == Some(self.agent.setup_id(Setup::Session).as_str())
            && value["error"]["code"] == NOT_SIGNED_IN
        {
            let login = self.agent.signs_in?;
            return Some(format!(
                "{} is not signed in on this computer. Run `{} {login}` in a terminal there, then start a new thread.",
                self.agent.name, self.named
            ));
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
}
