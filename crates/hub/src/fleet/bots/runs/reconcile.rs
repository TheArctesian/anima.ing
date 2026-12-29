//! The records of the runs beside an older release of the hub, which knows no record (THR-296, task
//! TH234; ROL-070): after a roll back, or while both releases run. It can clear a run and leave its
//! record open, or claim a run with no record.

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::super::{
    Error,
    store::active_run::{self, Gap},
};
use crate::{fleet::agent_threads::remote, ids::BotId};

/// Ends each record whose run is not active and opens one for each active run that has none, at
/// `now`, so that the end of that run is recorded. Without a gap it is one read.
///
/// The first statement locks the bots with a gap. Each later statement of the transaction reads
/// what was committed before it began (READ COMMITTED), so it sees each claim and release that the
/// lock waited for, and none can come between.
///
/// # Errors
/// `Database`.
pub(super) async fn records(pool: &PgPool, now: DateTime<Utc>) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    let gaps = active_run::gaps(&mut tx).await?;
    if gaps.is_empty() {
        return Ok(());
    }
    let bots: Vec<BotId> = gaps.iter().map(|gap| gap.bot).collect();
    active_run::end_left_open(&mut tx, &bots, now).await?;
    let account = remote::operator(&mut tx).await.ok();
    for Gap { bot, run, device } in gaps {
        let thread = match (run, device, account) {
            (Some(run), Some(_), Some(account)) => {
                remote::launch_thread(&mut *tx, account, run).await?
            }
            (run, None, _) => run,
            _ => None,
        };
        active_run::open_missing(&mut tx, bot, thread, now).await?;
    }
    tx.commit().await?;
    Ok(())
}
