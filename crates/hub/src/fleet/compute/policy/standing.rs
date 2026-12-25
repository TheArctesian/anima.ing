//! The policy that a daemon keeps for the models of voice control, also while the hub does not answer
//! (`contracts/compute/voice-models.md`, Section 4).

use daemon_core::model_work::voice::standing::{Refused, Standing};
use sqlx::PgPool;

use super::{Error, store};
use crate::{fleet::devices, ids::DeviceId, work::jobs};

/// Mains power, an active operator and the automatic hold of the hub do not stop voice (VOC-045), so the
/// answer does not have them. The daemon applies the quiet hours by its own clock.
pub fn standing(
    db: &PgPool,
    device: DeviceId,
) -> std::pin::Pin<Box<dyn Future<Output = Result<Standing, jobs::Error>> + Send + '_>> {
    Box::pin(async move {
        let node = devices::get(db, device)
            .await
            .map_err(|_| jobs::Error::ModelPolicy)?;
        let (policy, off) = read(db, device).await.map_err(|error| {
            tracing::error!(%error, %device, "could not read the policy of the voice models");
            jobs::Error::ModelPolicy
        })?;
        let refused = if off {
            Some(Refused::OffInHub)
        } else if node.maintenance {
            Some(Refused::Maintenance)
        } else {
            None
        };
        Ok(Standing::new(
            refused,
            policy.memory_share,
            policy.quiet_hours,
        ))
    })
}

async fn read(db: &PgPool, device: DeviceId) -> Result<(super::DevicePolicy, bool), Error> {
    let policy = store::policies(db)
        .await?
        .remove(&device)
        .unwrap_or_default();
    let off = jobs::machines(db)
        .await?
        .get(&device)
        .is_some_and(|machine| machine.off_by_operator);
    Ok((policy, off))
}
