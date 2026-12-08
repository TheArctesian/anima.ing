//! One event of GitHub for one bot, in one transaction: the bot is locked, the event is taken
//! one time only, the gate decides, and the trigger, the count of a pause, the login of an
//! account on the list and the audit entry are written together (THR-265, THR-267, THR-268,
//! THR-279, THR-280).

use std::net::{IpAddr, Ipv4Addr};

use super::{Event, Verdict, gate};
use crate::engine::sources::Scheduling;
use crate::fleet::bots::{
    Error, store,
    store::events::{self as taken, NewTrigger},
    trail,
};
use crate::fleet::events::{ClientAddr, Operator, Trail};
use crate::ids::{BotId, RepositoryId};

/// The hub reads GitHub by itself: no person and no address asked (LOG-014).
const HUB_CLIENT: ClientAddr = ClientAddr(IpAddr::V4(Ipv4Addr::LOCALHOST));

/// Uses `event` of `repository` for the bot `bot`. `None` when the bot is gone or already used
/// the event: a second delivery does nothing (THR-267).
///
/// # Errors
/// `Database`, `Unreadable` or `Audit`; the transaction is rolled back and the event stays
/// free, so the next round takes it.
pub(super) async fn take(
    s: &Scheduling,
    (bot, repository): (BotId, RepositoryId),
    event: &Event,
) -> Result<Option<Verdict>, Error> {
    let mut tx = s.pool.begin().await?;
    let Some(bot) = store::get(&mut tx, bot, true).await? else {
        return Ok(None);
    };
    if !taken::take(&mut tx, bot.id, &event.key, event.at).await? {
        return Ok(None);
    }
    let pending = taken::pending(&mut tx, bot.id).await?;
    let verdict = gate::verdict(&bot, event, pending);
    let trigger = match verdict.trigger() {
        Some((outcome, reason)) => {
            let row = NewTrigger {
                bot: bot.id,
                kind: event.kind,
                reference: &event.reference,
                repository,
                author: event.asker.filter(|_| event.kind.names_author()),
                author_login: (event.asker_login.as_deref()).filter(|_| event.kind.names_author()),
                at: event.at,
                outcome,
                reason,
            };
            Some(taken::add_trigger(&mut tx, &row).await?)
        }
        None => None,
    };
    match verdict {
        Verdict::Waits(_) => taken::keep_pending(&mut tx, (bot.id, &event.key), trigger).await?,
        Verdict::Skipped => taken::count_skipped(&mut tx, bot.id).await?,
        Verdict::Refused(_) => {}
    }
    if let (Some(asker), Some(login)) = (event.asker, event.asker_login.as_deref())
        && gate::may_ask(&bot, Some(asker))
    {
        taken::saw_login(&mut tx, (bot.id, asker), login).await?;
    }
    let entry = trail::triggered(&bot, event, repository, verdict);
    Trail::new(&s.bus, (Operator::hub(), HUB_CLIENT), s.clock.now())
        .write(&mut tx, entry)
        .await
        .map_err(Error::Audit)?;
    tx.commit().await?;
    Ok(Some(verdict))
}
