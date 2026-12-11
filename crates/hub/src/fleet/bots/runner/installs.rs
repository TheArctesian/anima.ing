//! The audit entry of an install on the runner (K12 Section 6, BOT-062, task TH217): `agent.install`
//! names the program, the version, the outcome, the cause, and the `https` source and the SHA-256
//! of the script that the runner checked before it ran. These are public values of the catalogue
//! of the runner; the channel checked their form (an `https` address with no user name, 64
//! hexadecimal digits) before they reach this module.
//!
//! I/O edge: a fault of the store goes to the log as its fault word only.

use anima_runner_channel::message::{Code, InstallOutcome, from_runner::Installed};
use serde_json::json;

use super::{
    super::{Error, trail::HUB_CLIENT},
    refreshes::Keeping,
};
use crate::fleet::events::{
    AuditAction, AuditTarget, Operator, Severity, Source, Trail, TrailEntry,
};

/// The audit target of an install: the programs of the runner of the hub.
const TARGET: AuditTarget = AuditTarget::Setting("bots.runner.programs");

impl Keeping {
    /// Writes `agent.install` for one `installed` frame. A fault of the store loses the entry and
    /// is logged; the install itself stands.
    pub async fn installed(&self, installed: &Installed) {
        let now = self.clock.now();
        let written = async {
            let mut tx = self.db.begin().await?;
            Trail::new(&self.bus, (Operator::hub(), HUB_CLIENT), now)
                .write(&mut tx, installed_entry(installed))
                .await
                .map_err(Error::Audit)?;
            tx.commit().await?;
            Ok::<(), Error>(())
        };
        if let Err(error) = written.await {
            tracing::warn!(job = "runner", fault = %error, "the audit entry of an install was not written");
        }
    }
}

const fn outcome_word(outcome: InstallOutcome) -> &'static str {
    match outcome {
        InstallOutcome::Installed => "installed",
        InstallOutcome::Present => "present",
        InstallOutcome::Failed => "failed",
    }
}

/// `agent.install`: the program, the version, the outcome and its cause, and the source and the
/// SHA-256 of the script when the catalogue has a recipe of the program (BOT-062).
#[must_use]
pub fn installed_entry(installed: &Installed) -> TrailEntry {
    let program = installed.program.as_str();
    let outcome = outcome_word(installed.outcome);
    let (severity, message) = match installed.outcome {
        InstallOutcome::Failed => (
            Severity::Warning,
            format!("The runner of the hub could not install {program}."),
        ),
        InstallOutcome::Installed | InstallOutcome::Present => (
            Severity::Info,
            format!(
                "The runner of the hub has {program} {}.",
                installed.version.as_str()
            ),
        ),
    };
    TrailEntry {
        source: Source::Hub,
        severity,
        device: None,
        message,
        action: AuditAction::Create,
        target: TARGET,
        change: json!({
            "action": "agent.install",
            "program": program,
            "version": installed.version.as_str(),
            "outcome": outcome,
            "cause": installed.cause.as_ref().map(Code::as_str),
            "source": installed.source,
            "sha256": installed.sha256,
        }),
    }
}
