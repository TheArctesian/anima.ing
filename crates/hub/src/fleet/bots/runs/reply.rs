//! The reply of a run to its issue or pull request (THR-270; K-E1 Sections 13.2 and 13.6; task
//! TH192 of docs/proposals/agent-threads.md).
//!
//! When the trigger of a run was an issue or a pull request, the final message of the run is its
//! reply: the hub posts it once, as one comment of its GitHub App, through `AddComment`. The run
//! has Full access (OD-THR134 A, R-765), so the post needs no approval. A run whose last act was to
//! ask the person posts nothing: its thread shows in "Needs you", and its final message is not the
//! answer.
//!
//! One run gives at most one comment. Only the caller that cleared the active run of the bot posts
//! (the clear is a compare-and-set on `bots.active_run`), and the change of K-E1 is never sent
//! again, also when GitHub gave no answer. A run that the hub lost (it restarted while the run
//! lived) posts nothing. The send and its record (K-E1 Section 13.6) are those of each change to
//! GitHub; no log line holds the text, the repository or a reply of GitHub (LOG-007).

mod body;
#[cfg(test)]
mod tests;

use uuid::Uuid;

use super::super::store::runs as stored;
use super::Running;
use crate::fleet::agent_threads;
use crate::ids::{BotId, DeviceId, RepositoryId};

/// The run whose reply the hub posts: the bot, the IDs that its trigger can name (the run, and
/// on a node the thread that the node bound), its thread, and its node (`None` on the hub).
pub(super) struct Ended {
    pub bot: BotId,
    pub run: Uuid,
    pub thread: Uuid,
    pub device: Option<DeviceId>,
}

/// Posts the reply of `ended` when its trigger was an issue or a pull request and its thread
/// holds a final message. Each failure is one line of fixed words in the process log.
pub(super) async fn post(running: &Running, ended: Ended) {
    if let Err(unposted) = send(running, &ended).await {
        tracing::info!(job = "bot_runs", %unposted, "a run has no reply on GitHub");
    }
}

/// Why a run that should reply has no reply on GitHub. Fixed words (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
enum Unposted {
    #[error("the run ended with no final message to post")]
    NoMessage,
    #[error("GitHub did not take the reply")]
    NotTaken,
}

/// Sends the reply of `ended`; `Ok` also for a trigger that takes no reply.
async fn send(running: &Running, ended: &Ended) -> Result<(), Unposted> {
    let Some((repository, number)) = replied_to(running, ended).await else {
        return Ok(());
    };
    let text = text(running, ended).await.ok_or(Unposted::NoMessage)?;
    running
        .forge
        .reply(repository, number, &text)
        .await
        .map_err(|_| Unposted::NotTaken)
}

/// The repository and the number of the issue or pull request of the trigger of `ended`; `None`
/// for a trigger of a run of GitHub, a time or a person.
async fn replied_to(running: &Running, ended: &Ended) -> Option<(RepositoryId, u64)> {
    let threads = [ended.run, ended.thread];
    let trigger = match stored::started_by(&running.pool, ended.bot, &threads).await {
        Ok(trigger) => trigger?,
        Err(error) => {
            tracing::warn!(job = "bot_runs", %error, "the trigger of an ended run was not read");
            return None;
        }
    };
    Some((trigger.repository?, body::issue_number(&trigger.reference)?))
}

/// The body of the reply of `ended`: its final message, made safe; `None` when it has none.
async fn text(running: &Running, ended: &Ended) -> Option<String> {
    let message = agent_threads::final_message(&running.pool, ended.thread, ended.device)
        .await
        .inspect_err(|error| {
            tracing::warn!(job = "bot_runs", %error, "the final message of a run was not read");
        })
        .ok()??;
    body::body(&message)
}
