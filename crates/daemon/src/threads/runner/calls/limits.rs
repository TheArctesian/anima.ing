//! The call that raises the soft limits of the runner.

use agent_threads::control::Outcome;

use super::super::Runner;

impl Runner {
    /// The soft limits one step up, kept across a restart (THR-114).
    pub(super) fn raise_limit(&mut self) -> Outcome {
        self.limits = self.limits.raised();
        self.save();
        Outcome::Limits {
            limits: self.limits,
        }
    }
}
