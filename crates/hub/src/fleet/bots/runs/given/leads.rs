//! The runs of the lead of a workstream (WKS-011 to WKS-013, WKS-047 to WKS-050). A bot does not know
//! what a workstream is: this port says which one a run leads, and gives the words of its prompt.

use async_trait::async_trait;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ids::BotId;

/// What asks for a run of a bot that can be a lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeadCause {
    /// A trigger of the kind WORKSTREAM, for this one.
    Workstream(Uuid),
    Schedule,
    ByHand,
}

/// What a run of a bot is, for the workstreams that it leads.
#[derive(Clone, PartialEq, Eq)]
pub enum Led {
    /// The bot leads no active workstream: the run is an ordinary one.
    None,
    /// The cause is a workstream that ended or has a different lead now.
    Gone,
    /// The time of the schedule came, and the lead knows each fact (WKS-047).
    NothingNew,
    /// The run leads a workstream; the text comes after the instructions of the bot.
    Leads { text: String },
}

/// The workstreams could not say it now; the owner wrote why to the log. The trigger waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the workstream of a lead could not be read")]
pub struct LeadsFailed;

/// The port to the workstreams, which the wiring fills.
#[async_trait]
pub trait Leads: Send + Sync {
    /// Says what a run of `bot` for `cause` is. It writes nothing.
    async fn led(&self, bot: BotId, cause: LeadCause) -> Result<Led, LeadsFailed>;

    /// Binds `run` of `bot` to its workstream before a computer can see the launch, in a committed
    /// transaction, with the facts that its prompt tells. Gives what the run is now, as [`Self::led`].
    async fn bind(&self, run: Uuid, bot: BotId, cause: LeadCause) -> Result<Led, LeadsFailed>;

    /// The launch of `run` is queued: the lead knows the facts of its prompt, in the transaction of `conn`.
    async fn started(&self, conn: &mut PgConnection, run: Uuid) -> Result<(), LeadsFailed>;

    /// No launch was queued for `run`: takes its binding away.
    async fn unbind(&self, run: Uuid);

    /// No program ran for `run`: the lead does not know what its prompt told. Does nothing for a run that
    /// leads no workstream, and for a repeat.
    async fn lost(&self, run: Uuid) -> Result<(), LeadsFailed>;
}
