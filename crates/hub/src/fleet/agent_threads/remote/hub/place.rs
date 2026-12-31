//! The runner of the hub as a session on the hub uses it (TH210, OD-THR151 A, R-780).
//! The bots domain holds the runner (K12) and serves [`OnHub`]; `agent_threads` may not import
//! `bots` (REPO-004), so the K1 roots of this domain reach it through [`HubPlace`], which the schema
//! holds and the start of the runs fills.

use std::sync::{Arc, OnceLock};

use async_trait::async_trait;
use uuid::Uuid;

use super::super::{
    Actor, Caller, Error, LaunchReceipt, MutationPace, Payload, Program, commands::CommandReceipt,
    control::Offer,
};
use super::HubStart;

/// A start of a session on the hub, as `startAgentSession` admits it.
pub(in crate::fleet) struct HubRequest {
    pub account: Uuid,
    pub actor: Actor,
    pub start: HubStart,
    /// The repository of the project, `host/owner/name`, whose worktree the run gets (THR-271).
    pub repository: String,
    /// The person or the tool saw the warning of THR-290.
    pub hub_load: bool,
}

/// A command of a thread on the hub (`sendAgentThreadPrompt`, `answerAgentThreadRequest`,
/// `stopAgentThread`).
pub(in crate::fleet) struct HubCommand {
    pub account: Uuid,
    pub actor: Actor,
    pub caller: Caller,
    pub command: String,
    pub thread: Uuid,
    pub payload: Payload,
}

/// Why a start on the hub did not happen. Fixed words: never a value of the input.
#[derive(Debug, thiserror::Error)]
pub(in crate::fleet) enum HubRefusal {
    /// A refusal of the launch itself (`LAUNCH_CONFLICT`, `RATE_LIMITED`, `COMMANDS_FULL`).
    #[error("{0}")]
    Launch(#[from] Error),
    #[error("the runner of the hub is not ready")]
    RunnerNotReady,
    #[error("the program is not installed on the hub")]
    ProgramNotInstalled,
    #[error("the hub holds no copy of the sign-in of the program")]
    SignInMissing,
    /// The hub has no such account of the program.
    #[error("the hub has no such account of the program")]
    Account,
    #[error("the warning about the load of a small hub was not confirmed")]
    HubLoad,
    #[error("the hub cannot clone the repository of the project")]
    Repository,
    #[error("GitHub could not give what the run needs now")]
    Unreached,
    /// The hub could not read or open what the start needs (its database, the sealed copy of the
    /// sign-in); the caller logs the fixed words of its source.
    #[error("the start on the hub failed")]
    Failed,
}

/// The runner of the hub, for the starts and the commands of sessions on the hub.
#[async_trait]
pub(in crate::fleet) trait OnHub: Send + Sync {
    /// Starts a session on the runner of the hub, after the gates of a run of a bot on the hub
    /// (R-780): a runner that is READY with the program, a copied sign-in, the
    /// warning of THR-290 and a worktree of the project.
    async fn start(
        &self,
        request: HubRequest,
        pace: &MutationPace,
    ) -> Result<LaunchReceipt, HubRefusal>;

    /// Admits a command of a thread on the hub and gives it to its run (K12 Section 7.4).
    async fn command(
        &self,
        request: HubCommand,
        pace: &MutationPace,
    ) -> Result<CommandReceipt, Error>;

    /// The live offer of the run of the thread `thread` (K12 Section 7.3), if one is fresh.
    fn offer(&self, thread: Uuid) -> Option<Offer>;

    /// The count of active runs on the runner when it can take a session of `program` now: it is
    /// READY with the program and a free slot, and the hub holds the sign-in of
    /// `account`, or of the default account of the program. `None` when it cannot: "any device" then does not pick the hub (THR-291).
    async fn load(&self, program: Program, account: Option<Uuid>) -> Option<u32>;
}

/// Where the K1 roots find the runner of the hub. Empty until the runs start; then each start on
/// the hub is `UNAVAILABLE`. Cheap to clone.
#[derive(Clone, Default)]
pub(crate) struct HubPlace(Arc<OnceLock<Arc<dyn OnHub>>>);

impl HubPlace {
    /// Serves the sessions on the hub with `on_hub`; a second call changes nothing.
    pub(in crate::fleet) fn serve(&self, on_hub: Arc<dyn OnHub>) {
        let _ = self.0.set(on_hub);
    }

    /// The runner of the hub, once the runs serve it.
    pub(in crate::fleet) fn get(&self) -> Option<Arc<dyn OnHub>> {
        self.0.get().cloned()
    }
}
