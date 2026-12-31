//! A run by hand (`runBot`; THR-264, THR-276, THR-283; TH193, R-768): one trigger of the kind
//! MANUAL that the gate of a time of the schedule decides, and that the next round of the runs
//! starts. A wait or a refusal is the answer, not an error. A retry with the same request gives the
//! same trigger and writes nothing.

use chrono::{DateTime, SecondsFormat, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::super::{
    Error,
    events::Verdict,
    model::{Bot, Place, Reason, Trigger, TriggerKind},
    schedule::{Node, Nodes, Start, gate},
    store::{self, events::count_skipped, triggers},
    trail,
};
use crate::{fleet::events::TrailEntry, ids::BotId};

/// What `runBot` wrote: the trigger, and its audit entry when it is new.
pub struct ByHand {
    pub trigger: Trigger,
    pub entry: Option<TrailEntry>,
}

/// Writes the trigger of the run by hand `request` of `bot` at `now`, in the transaction of
/// `conn`, with the facts of its node from `nodes`. A node whose facts cannot be read counts as
/// down: the trigger waits, and the round of the runs reads the node again.
///
/// # Errors
/// `NotFound`; `RequestTaken` when `request` already started a run of a different bot;
/// `Unreadable` or `Database`.
pub async fn run_by_hand(
    conn: &mut PgConnection,
    (bot, request): (BotId, Uuid),
    nodes: &dyn Nodes,
    now: DateTime<Utc>,
) -> Result<ByHand, Error> {
    if let Some(trigger) = triggers::by_request(conn, request).await? {
        return if trigger.bot == bot {
            Ok(ByHand {
                trigger,
                entry: None,
            })
        } else {
            Err(Error::RequestTaken)
        };
    }
    let locked = store::get(conn, bot, true).await?.ok_or(Error::NotFound)?;
    let verdict = gate::verdict(&locked, node_of(&locked, nodes).await, false);
    let reference = now.to_rfc3339_opts(SecondsFormat::Secs, true);
    let id =
        triggers::add_by_hand(conn, (bot, request, now), &reference, verdict.trigger()).await?;
    if verdict == Verdict::Skipped(Reason::Paused) {
        count_skipped(conn, bot).await?;
    }
    let entry = trail::decided(
        &locked,
        (TriggerKind::Manual, &reference),
        verdict.trigger(),
    );
    let trigger = triggers::by_request(conn, request)
        .await?
        .filter(|trigger| trigger.id == id)
        .ok_or(Error::Unreadable)?;
    Ok(ByHand {
        trigger,
        entry: Some(entry),
    })
}

/// The facts of the node of `bot`; `None` on the hub.
async fn node_of(bot: &Bot, nodes: &dyn Nodes) -> Option<Node> {
    let definition = &bot.definition;
    let Place::Node { device, folder } = &definition.place else {
        return None;
    };
    let start = Start {
        project: definition.project,
        folder,
        program: definition.program,
    };
    Some(nodes.node(*device, start).await.unwrap_or(Node {
        up: false,
        takes_work: None,
        threads_here: None,
        silent_since: None,
    }))
}
