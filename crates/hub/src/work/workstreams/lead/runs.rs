//! The runs of the lead, and the answer to each of their calls (WKS-013 to WKS-015). A call finds
//! its workstream from its run, never from its arguments. The check, the change and the audit entry
//! are one transaction, with the workstream locked and the end of the run held back. No answer to a
//! refused call, no entry and no log repeats a value of the call (LOG-007).

use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    calls::{self, BadCall, Call},
    doing::{Done, apply},
    pace::Pace,
    starting,
};
use crate::{
    clock::Clock,
    fleet::{
        agent_threads,
        bots::{self, runs::PieceStarts},
        events::{Bus, ClientAddr, Operator, Trail},
    },
    ids::{BotId, DeviceId, WorkstreamId},
    work::workstreams::{Error, model::Workstream, store},
};

/// Records that `run` leads the workstream `of`.
///
/// # Errors
/// `Database`, also when there is no such workstream or the run has a record.
pub async fn record(
    conn: &mut PgConnection,
    run: Uuid,
    of: WorkstreamId,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    store::add_lead_run(conn, run, of, now).await
}

/// What the hub started a run for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leading {
    /// It leads no workstream.
    None,
    Workstream,
    /// It must not start: it would lead a workstream that is gone (WKS-050), or work on a piece that the
    /// person took back (WKS-051).
    Gone,
}

/// Says whether the hub started `run` to lead a workstream.
///
/// # Errors
/// `Database`.
pub async fn leading(conn: &mut PgConnection, run: Uuid) -> Result<Leading, Error> {
    Ok(match store::binding(&mut *conn, run).await? {
        Some(Some(_)) => Leading::Workstream,
        Some(None) => Leading::Gone,
        // The person can take a piece back before the computer claims its agent.
        None if store::may_start(&mut *conn, run).await? == Some(false) => Leading::Gone,
        None => Leading::None,
    })
}

/// A run, its thread (the reserved runner UUID) and the device whose daemon asks for it.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub id: Uuid,
    pub thread: Uuid,
    pub device: DeviceId,
}

/// What a run asks. It is text of an agent, so it has no `Debug`.
pub enum Asked {
    Tools,
    Call {
        name: String,
        arguments: Option<Value>,
    },
}

pub enum Answer {
    /// The run is not open on the device, or it is not a run of the lead of a workstream now.
    Unknown,
    /// The run made 60 calls in the last minute.
    TooMany,
    /// The object with the list of the tools.
    Tools(Value),
    Said {
        content: String,
        refused: bool,
    },
}

/// The tools of the leads of this hub.
pub struct LeadTools {
    db: PgPool,
    bus: Bus,
    clock: Arc<dyn Clock>,
    pace: Pace,
    starts: PieceStarts,
}

impl LeadTools {
    #[must_use]
    pub fn new((db, starts): (PgPool, PieceStarts), bus: Bus, clock: Arc<dyn Clock>) -> Self {
        Self {
            db,
            bus,
            clock,
            pace: Pace::default(),
            starts,
        }
    }

    /// Answers what `run` asks, from the address `client` of its device.
    ///
    /// # Errors
    /// `Database`, `Unreadable`, `Encoding` or `Audit`; then nothing changed.
    pub async fn answer(
        &self,
        run: Run,
        client: ClientAddr,
        asked: Asked,
    ) -> Result<Answer, Error> {
        let now = self.clock.now();
        let mut tx = self.db.begin().await?;
        let Some(of) = store::workstream_of_run(&mut *tx, run.id).await? else {
            return Ok(Answer::Unknown);
        };
        // Before the lock: a run that calls too often never waits for the row of the person.
        if !self.pace.admit(run.id, now) {
            return Ok(Answer::TooMany);
        }
        let Some((bot, workstream)) = led(&mut tx, run, of).await? else {
            return Ok(Answer::Unknown);
        };
        let Asked::Call { name, arguments } = asked else {
            return Ok(Answer::Tools(calls::list()));
        };
        let mut ready = None;
        let mut done = match calls::parse(&name, arguments) {
            Ok(Call::Start(start)) => {
                let leading = (run.id, bot, &workstream);
                let asked = (&start, &self.starts);
                let (done, start) = starting::prepare(&mut tx, leading, asked, now).await?;
                ready = start;
                done
            }
            Ok(call) => apply(&mut tx, (run.id, &workstream), &call, now).await?,
            Err(BadCall::Fields(fields)) => Done::invalid(&fields),
            Err(bad) => Done::refused(bad.to_string()),
        };
        if let Some(entry) = done.entry.take() {
            Trail::new(&self.bus, (Operator::bot(bot), client), now)
                .write(&mut tx, entry)
                .await
                .map_err(Error::Audit)?;
        }
        tx.commit().await?;
        if let Some(ready) = ready
            && let Some(refused) = ready.queue(&self.db, &self.starts).await?
        {
            done = refused;
        }
        Ok(Answer::Said {
            content: done.content,
            refused: done.refused,
        })
    }
}

/// The bot of `run` and the workstream `of`, locked, when the bot leads it now. The lock of the
/// workstream comes before the one of the run: the end of a run takes no workstream. The launch is
/// read again after the locks, because the person may take the sharing or the device away while the
/// call waits. That read takes no lock, so it cannot block the removal of a device.
async fn led(
    conn: &mut PgConnection,
    run: Run,
    of: WorkstreamId,
) -> Result<Option<(BotId, Workstream)>, Error> {
    let Some(workstream) = store::lock(conn, of).await? else {
        return Ok(None);
    };
    let bot = bots::open_run(conn, run.id, run.device).await;
    let bot = bot.map_err(Error::Lead)?;
    if !agent_threads::may_run(conn, run.device, (run.id, run.thread)).await? {
        return Ok(None);
    }
    let leads = bot.filter(|bot| workstream.definition.lead == Some(*bot));
    Ok(leads.map(|bot| (bot, workstream)))
}
