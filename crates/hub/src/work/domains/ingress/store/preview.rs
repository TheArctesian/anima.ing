//! The selected connection, current credential and ingress receipt in one read-only snapshot.

use sqlx::PgPool;
use uuid::Uuid;

use super::{Error, Principal, Proposal, credentials, current, selected_zone};
use crate::clock::Clock;

pub(in crate::work::domains) struct Snapshot {
    pub zone: String,
    pub receipt: Proposal,
}

pub(in crate::work::domains) async fn read(
    db: &PgPool,
    who: Principal,
    connection: Uuid,
    clock: &dyn Clock,
) -> Result<Option<Snapshot>, Error> {
    let mut tx = db.begin().await?;
    sqlx::query("set transaction isolation level repeatable read read only")
        .execute(&mut *tx)
        .await?;
    let token = credentials::observed(&mut tx, who).await?;
    let selected = selected_zone(&mut tx, who, connection, false).await?;
    let now = clock.now();
    let authorized = token.is_some_and(|token| {
        if who.browser {
            token.reviews(who.requester, now)
        } else {
            token.represents(Some(who.requester), now)
        }
    });
    if !authorized {
        return Err(Error::RequesterUnavailable);
    }
    let Some(zone) = selected else {
        return Ok(None);
    };
    let receipt = current(&mut tx, connection).await?.ok_or(Error::Changed)?;
    tx.commit().await?;
    Ok(Some(Snapshot { zone, receipt }))
}
