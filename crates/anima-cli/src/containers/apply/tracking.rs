//! Follow one existing Compose apply without submitting or retrying a write.
use serde::{Deserialize as _, Deserializer};
use std::{sync::OnceLock, time::Duration};
use tokio::sync::Semaphore;

use super::{
    Failure, Hub, Status,
    application_apply_status::ApplicationApplyStatusApplicationApply as Receipt, status,
};
use crate::hosting::watch_receipts;

// Bound concurrent multi-read calls in one MCP process. Ordinary reads stay independent.
static TRACKERS: Semaphore = Semaphore::const_new(4);

pub(super) fn checks<'de, D: Deserializer<'de>>(input: D) -> Result<Option<u16>, D::Error> {
    match Option::<u16>::deserialize(input)? {
        value @ (None | Some(1..=20)) => Ok(value),
        _ => Err(serde::de::Error::custom("Choose 1 to 20 checks")),
    }
}

impl Status {
    pub(crate) async fn read(self, hub: &Hub) -> Result<Receipt, Failure> {
        let checks = self.checks.unwrap_or(1);
        if checks == 1 {
            return status(hub, self.id).await;
        }
        let binding = OnceLock::new();
        let follow = watch_receipts(
            || async {
                let row = status(hub, self.id.clone()).await?;
                let (app, device) =
                    binding.get_or_init(|| (row.application_id.clone(), row.device_id.clone()));
                if &row.application_id != app
                    || &row.device_id != device
                    || app.trim().is_empty()
                    || device.trim().is_empty()
                {
                    return Err(Failure::Conflict {
                        message: "Cannot confirm the same application and machine for this apply."
                            .to_owned(),
                    });
                }
                Ok(row)
            },
            |receipt| {
                !matches!(
                    receipt.state.as_str(),
                    "queued" | "claimed" | "preparing" | "running" | "finishing"
                )
            },
            checks,
            None,
        );
        Ok(bounded(&TRACKERS, Duration::from_secs(25), follow)
            .await?
            .request)
    }
}

// If a later read is unresolved, do not report an earlier observation as current.
async fn bounded<T>(
    slots: &Semaphore,
    deadline: Duration,
    follow: impl Future<Output = Result<T, Failure>>,
) -> Result<T, Failure> {
    let _permit = slots.try_acquire().map_err(|_| Failure::Conflict {
        message: "Too many active Compose watches. Read once or try later.".to_owned(),
    })?;
    tokio::time::timeout(deadline, follow)
        .await
        .map_err(|_| Failure::NotDelivered {
            message: "Tracking timed out. Check the same apply ID again.".to_owned(),
        })?
}

#[cfg(test)]
mod tests {
    use super::{Duration, Failure, Semaphore, bounded};

    #[tokio::test]
    async fn h160_excess_tracking_never_starts_and_timeout_releases_the_slot() {
        let slots = Semaphore::new(1);
        let active = slots.acquire().await.unwrap();
        let refused =
            bounded::<()>(&slots, Duration::ZERO, async { panic!("no read expected") }).await;
        assert!(matches!(refused, Err(Failure::Conflict { .. })));
        drop(active);
        let timeout = bounded::<()>(&slots, Duration::ZERO, std::future::pending()).await;
        assert!(matches!(timeout, Err(Failure::NotDelivered { .. })));
        assert_eq!(slots.available_permits(), 1);
    }
}
