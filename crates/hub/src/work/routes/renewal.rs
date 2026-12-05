//! The rounds of the certificates of the routes (Section 12.5, task H22): a new order for each
//! proven name that needs one, and the warning before a certificate ends (CHK-007, NOT-006).
//! The hub runs no round on a timer yet: it has no ACME account (Section 12.9, OD-HOST-44).

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::{Error, Ordering, order_certificate, proof::Proof, store};
use crate::fleet::notifications::{self, Expiring};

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
            Ok(false) => {}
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
