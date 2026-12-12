//! The rounds of the routes (Section 12.4, Section 12.5, tasks H21 and H22): a new read of the
//! proof of each name, a new order for each proven name that needs one, and the warning before a
//! certificate ends (CHK-007, NOT-006). The hub runs [`round`] on a timer; until the operator
//! gives an ACME account (Section 12.9, OD-HOST-44) its issuer answers "not configured", so the
//! order of each proven name fails and waits longer each time.

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::{Error, Ordering, Settings, check, order_certificate, proof::Proof, store};
use crate::fleet::notifications::{self, Expiring};

/// What one [`round`] did. Holds no name and no key (LOG-007).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Round {
    /// The routes whose proof was read.
    pub checked: u32,
    /// The routes whose name is proven after the read.
    pub proven: u32,
    /// The routes whose row could not be read or kept; the round goes on without them.
    pub unread: u32,
    pub renewed: Renewed,
    /// The certificates whose warning was queued.
    pub warned: u32,
}

/// One round of the routes at `now`: reads the proof of each route (DNS, SF-234), then orders
/// what is due through the issuer of `ordering` after its CAA check, then queues the warnings.
///
/// One route that cannot be read stops nothing: it is counted in [`Round::unread`]. The warnings
/// run even when the orders fail.
///
/// # Errors
/// `Database` when the list cannot be read; the first error of the orders or the warnings.
pub async fn round(
    ordering: Ordering<'_>,
    settings: &Settings,
    now: DateTime<Utc>,
) -> Result<Round, Error> {
    let mut done = Round::default();
    for route in store::list(ordering.db, None).await? {
        // A connection for each read, so a slow resolver holds none of the pool.
        let checked = async {
            let mut conn = ordering.db.acquire().await?;
            check(&mut conn, (ordering.resolver, settings), route.id, now).await
        };
        match checked.await {
            Ok(checked) => {
                done.checked += 1;
                done.proven += u32::from(checked.proof == Proof::Proven);
            }
            // Removed or checked by another observer while the round ran.
            Err(Error::NotFound | Error::ProofSuperseded) => {}
            Err(_) => done.unread += 1,
        }
    }
    let renewed = order_due(ordering, now).await;
    let warned = warn_expiring(ordering.db, now).await;
    done.renewed = renewed?;
    done.warned = warned?;
    Ok(done)
}

/// What one round of orders did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Renewed {
    pub stored: u32,
    /// Orders that the CAA records or the authority stopped; each waits longer for the next.
    pub failed: u32,
}

/// Orders a certificate for each proven name with a TLS of the hub that has none or one that
/// ends within 30 days. A stream has no TLS of the hub. One refused name does not stop the round.
///
/// # Errors
/// `Database`, `Unreadable` or `Seal`.
pub async fn order_due(ordering: Ordering<'_>, now: DateTime<Utc>) -> Result<Renewed, Error> {
    let mut renewed = Renewed::default();
    for route in store::list(ordering.db, None).await? {
        if route.proof != Proof::Proven || route.kind.is_stream() {
            continue;
        }
        match order_certificate(ordering, route.id, now).await {
            Ok(true) => renewed.stored += 1,
            // Removed while the round ran.
            Ok(false) | Err(Error::NotFound) => {}
            Err(Error::Issue(_) | Error::Caa(_)) => renewed.failed += 1,
            Err(error) => return Err(error),
        }
    }
    Ok(renewed)
}

/// Queues the warning for each certificate that crossed a threshold of the installation since
/// the last one announced. Returns how many certificates were announced.
///
/// # Errors
/// `Database`, `Unreadable` or `Notifications`.
pub async fn warn_expiring(db: &PgPool, now: DateTime<Utc>) -> Result<u32, Error> {
    let mut warned = 0;
    for id in store::with_certificate(db).await? {
        let mut tx = db.begin().await?;
        let Some((name, not_after, warned_days)) = store::lock_warning(&mut tx, id).await? else {
            continue;
        };
        let expiring = Expiring {
            subject: &name,
            not_after,
            warned_days,
        };
        let announced = notifications::warn_expiring(&mut tx, expiring, now)
            .await
            .map_err(Error::Notifications)?;
        if let Some(days) = announced {
            store::set_warned(&mut tx, id, days).await?;
            warned += 1;
        }
        tx.commit().await?;
    }
    Ok(warned)
}
