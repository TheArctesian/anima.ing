//! What the hub knows of the node of a bot at a time of its schedule (THR-264, THR-265,
//! OD-THR133): whether its daemon reports, and its two switches as the last claim of the work route
//! said them. The facts live in other domains (`metrics`, `jobs`, `agent_threads`), so the wiring
//! fills this port, and `bots` imports none of them (K3).
//!
//! The hub learns both switches only from the claims of the work route (K10 Sections 3 and 6.5):
//! "takes work" (USE-004) from `switch`, and "Threads may start here" (TH33) from `threads` and the
//! folders that the claim offers. A node that never claimed has no fact; the gate reads that as
//! off, with the reason of K1 (`WORK_OFF`, `THREADS_OFF`), because no start can reach it.

use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::{
    fleet::bots::model::{Program, Reason},
    ids::{DeviceId, ProjectId},
};

/// The facts of one node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
    /// The daemon of the node reports (MET-018): its metrics are not stale.
    pub up: bool,
    /// "Takes work" (USE-004): on at the machine, not off in the hub and not held off. `None`
    /// when the node never asked this hub for work.
    pub takes_work: Option<bool>,
    /// "Threads may start here" (TH33) is on, and its list holds the folder of the bot for its
    /// program and project. `None` when the node never offered a start.
    pub threads_here: Option<bool>,
    /// Since when the hub knows that the daemon of the node does not report; `None` while it reports. A
    /// time in which the hub itself was off is not in it (THR-338).
    pub silent_since: Option<DateTime<Utc>>,
}

impl Node {
    /// The switch that stops a start, in the order of OD-THR133: "takes work", then "Threads
    /// may start here". A fact that the hub does not hold counts as off.
    #[must_use]
    pub const fn switched_off(self) -> Option<Reason> {
        if !matches!(self.takes_work, Some(true)) {
            Some(Reason::WorkOff)
        } else if !matches!(self.threads_here, Some(true)) {
            Some(Reason::ThreadsOff)
        } else {
            None
        }
    }
}

/// The start that a bot asks of its node: the folder of its place, for its program and project.
#[derive(Clone, Copy, Debug)]
pub struct Start<'a> {
    pub project: ProjectId,
    pub folder: &'a str,
    pub program: Program,
}

/// One limit window of the account that a node uses for a program (`agentUsage.accounts`, TH180;
/// THR-276).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    /// The program said that the account reached the limit of this window (THR-191).
    pub reached: bool,
    /// When the window starts again; `None` when the program gave no time.
    pub resets_at: Option<DateTime<Utc>>,
}

/// The facts of a node could not be read; the cause is kept for the log of the wiring.
#[derive(Clone, Debug, thiserror::Error)]
#[error("the facts of the node cannot be read: {0}")]
pub struct NodeUnreadable(pub Arc<dyn std::error::Error + Send + Sync>);

/// The port that the wiring fills with the facts of the domains that hold them.
#[async_trait]
pub trait Nodes: Send + Sync {
    /// The facts of `device` for `start`, now.
    ///
    /// # Errors
    /// [`NodeUnreadable`] when a fact cannot be read.
    async fn node(&self, device: DeviceId, start: Start<'_>) -> Result<Node, NodeUnreadable>;

    /// The limit windows of the account that `device` uses for `program`, as its newest report
    /// gave them; empty when the node reported no account (THR-276).
    ///
    /// # Errors
    /// [`NodeUnreadable`] when the reports cannot be read.
    async fn windows(
        &self,
        device: DeviceId,
        program: Program,
    ) -> Result<Vec<Window>, NodeUnreadable>;

    /// Whether the Anima.ing of `device` can give a run the tools of a lead (WKS-049).
    ///
    /// # Errors
    /// [`NodeUnreadable`] when the last offer of the node cannot be read.
    async fn gives_lead_tools(&self, device: DeviceId) -> Result<bool, NodeUnreadable>;
}

/// The facts of a test: each node is the same `Node`, and each account has the same windows.
#[cfg(feature = "test-support")]
pub struct Fixed(pub Node, pub Vec<Window>);

#[cfg(feature = "test-support")]
#[async_trait]
impl Nodes for Fixed {
    async fn node(&self, _: DeviceId, _: Start<'_>) -> Result<Node, NodeUnreadable> {
        Ok(self.0)
    }

    async fn windows(&self, _: DeviceId, _: Program) -> Result<Vec<Window>, NodeUnreadable> {
        Ok(self.1.clone())
    }

    async fn gives_lead_tools(&self, _: DeviceId) -> Result<bool, NodeUnreadable> {
        Ok(true)
    }
}
