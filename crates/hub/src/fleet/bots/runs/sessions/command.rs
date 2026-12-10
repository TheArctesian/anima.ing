//! A command of a session on the hub (TH210, R-NEW-hubsessions; K12 Section 7.4): admitted with the
//! receipts and the checks of the live offer of K10 Section 6.5, committed, then given to the run
//! at once in a frame `command`. The runner answers `commandResult`, which the follower of the run
//! records ([`super::follow`]). A frame that the runner cannot take refuses the command with
//! `busy`.

use anima_runner_channel::message::from_hub::{Command, Payload};
use uuid::Uuid;

use super::HubSessions;
use crate::fleet::agent_threads::{
    MutationPace,
    remote::{
        Error,
        hub::{self, CommandReceipt, Commanded, HubCommand, OnHub as _},
    },
};

/// Admits `request` and gives it to its run (see the module).
pub(super) async fn command(
    sessions: &HubSessions,
    request: HubCommand,
    pace: &MutationPace,
) -> Result<CommandReceipt, Error> {
    let running = &sessions.running;
    let offer = sessions.offer(request.thread);
    let mut tx = running.pool.begin().await?;
    let admitted = hub::admit_command(
        &mut tx,
        (request.account, request.actor, (pace, request.caller)),
        (&request.command, request.thread),
        (request.payload, offer.as_ref()),
    )
    .await?;
    let (receipt, payload, run) = match admitted {
        Commanded::Prior(receipt) => return Ok(receipt),
        Commanded::New {
            receipt,
            payload,
            run,
        } => (receipt, payload, run),
    };
    let frame = Uuid::now_v7();
    let command = Command {
        run,
        id: frame,
        payload: Payload::Other(serde_json::to_value(&payload)?),
    };
    // The receipt commits before the frame leaves, so a quick `commandResult` finds its row.
    tx.commit().await?;
    sessions
        .live
        .sent(frame, (run, request.account, request.command.clone()));
    if running.link.command(command).is_ok() {
        return Ok(receipt);
    }
    sessions.live.answered(frame);
    let mut conn = running.pool.acquire().await?;
    hub::undelivered(&mut conn, (request.account, &request.command)).await
}
