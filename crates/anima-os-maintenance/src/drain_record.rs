//! The phases of the last restart drain, kept in `/persist` so that they stay after the restart
//! (AOS-046). The record is a report: it decides nothing.
#[cfg(test)]
mod tests;

use crate::{Error, Operation, read_receipt, write_receipt};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const RECORD: &str = "/persist/anima-admission/restart-drain.json";
const PHASE_LIMIT: usize = 16;
const NAME_LIMIT: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    /// New work is held and the running work is observed.
    Preparing,
    /// Work that holds the restart is still running; the restart was deferred.
    Waiting,
    /// The containers that stay off were stopped.
    WorkloadsStopped,
    /// The restart was sent.
    Dispatching,
    /// The restart was not sent, and new work is admitted again.
    Reopened,
    /// The device started again after a restart that was sent.
    Restarted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub phase: Phase,
    pub at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrainRecord {
    schema: u32,
    pub id: Uuid,
    pub operation: Operation,
    pub boot: Uuid,
    pub phases: Vec<Step>,
    pub waiting_on: Vec<String>,
    pub stopped: Vec<String>,
    pub restart_after: Vec<String>,
}

impl DrainRecord {
    #[must_use]
    pub fn begin(id: Uuid, operation: Operation, boot: Uuid, at: u64) -> Self {
        Self {
            schema: 1,
            id,
            operation,
            boot,
            phases: vec![Step {
                phase: Phase::Preparing,
                at,
            }],
            waiting_on: Vec::new(),
            stopped: Vec::new(),
            restart_after: Vec::new(),
        }
    }

    /// Add a phase; the oldest phases go first when the record is full.
    pub fn step(&mut self, phase: Phase, at: u64) {
        if self.phases.len() >= PHASE_LIMIT {
            self.phases.remove(0);
        }
        self.phases.push(Step { phase, at });
    }

    pub fn waiting(&mut self, jobs: &[String], at: u64) {
        self.waiting_on = bounded(jobs);
        self.step(Phase::Waiting, at);
    }

    pub fn drained(&mut self, stopped: &[String], restart_after: &[String], at: u64) {
        self.waiting_on.clear();
        self.stopped = bounded(stopped);
        self.restart_after = bounded(restart_after);
        self.step(Phase::WorkloadsStopped, at);
    }

    #[must_use]
    pub fn last(&self) -> Option<Phase> {
        self.phases.last().map(|step| step.phase)
    }

    /// On a new boot after a restart that was sent, the drain ends with `restarted`.
    /// Returns whether the record changed.
    pub fn started(&mut self, boot: Uuid, at: u64) -> bool {
        if self.boot == boot || self.last() != Some(Phase::Dispatching) {
            return false;
        }
        self.step(Phase::Restarted, at);
        true
    }

    /// A system drive that takes no more writes needs the restart, so it cannot hold it.
    ///
    /// # Errors
    /// The record could not be saved.
    pub fn save(&self) -> Result<(), Error> {
        match write_receipt(RECORD, self) {
            Err(error) if crate::system_refuses_writes() => {
                eprintln!("anima-os-maintenance: the restart goes on without its record: {error}");
                Ok(())
            }
            saved => saved,
        }
    }

    /// # Errors
    /// The record is unprotected, too large or invalid.
    pub fn read() -> Result<Option<Self>, Error> {
        read_receipt(RECORD, 16_384)
    }
}

fn bounded(names: &[String]) -> Vec<String> {
    names.iter().take(NAME_LIMIT).cloned().collect()
}

/// Mark the end of the drain on the first start after its restart.
///
/// # Errors
/// The record could not be read or saved.
pub fn after_start(boot: Uuid, at: u64) -> Result<(), Error> {
    if let Some(mut record) = DrainRecord::read()?
        && record.started(boot, at)
    {
        record.save()?;
    }
    Ok(())
}
