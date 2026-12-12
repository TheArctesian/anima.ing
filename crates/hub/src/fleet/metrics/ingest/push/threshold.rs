//! Additive H125 observations cannot replace the ordinary accepted K8 samples.

use sqlx::{Acquire as _, PgConnection};

use super::{Push, Rows};
use crate::{
    clock::Clock,
    fleet::metrics::{
        ingest::{Error, device_key, store as enrollment},
        store::threshold,
    },
};

/// This runs under the device and daemon locks already taken by the batch writer.
pub(super) async fn observe(
    conn: &mut PgConnection,
    push: &Push<'_>,
    rows: &Rows,
    clock: &dyn Clock,
) -> Result<(), Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(());
    }
    let Some(signer) = push.threshold_signer else {
        return Ok(());
    };
    let mut private = conn.begin().await?;
    let decision = async {
        if !threshold::lock_sources(&mut private, push.device).await? {
            return Ok(());
        }
        let now = clock.now();
        if !enrollment::lock_token(&mut private, push.device, push.token, now).await?
            || !device_key::store::still_confirmed(&mut private, push.device, signer).await?
        {
            return Ok(());
        }
        if let Some(generations) = threshold::current_generations(&mut private, push.device).await?
        {
            threshold::admit(&mut private, push.device, generations, &rows.values, now).await?;
        }
        Ok::<(), crate::fleet::metrics::Error>(())
    }
    .await;
    match decision {
        Ok(()) => private.commit().await?,
        Err(_) => {
            private.rollback().await?;
            tracing::warn!(
                domain = "metrics",
                "threshold evidence could not be recorded"
            );
        }
    }
    Ok(())
}
