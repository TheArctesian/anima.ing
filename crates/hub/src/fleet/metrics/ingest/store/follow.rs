//! The single opaque current-enrollment proof that Metrics supplies to H92.

use std::{future::Future, pin::Pin};

use chrono::{DateTime, Utc};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::Sha256;
use sqlx::PgConnection;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{
    fleet::devices::{self, MetricsSource},
    ids::DeviceId,
    work::jobs::{Enrollment, EnrollmentCheck, EnrollmentResult},
};

use super::super::device_key;

pub(crate) struct FollowEnrollments(Zeroizing<[u8; 32]>);

impl Default for FollowEnrollments {
    fn default() -> Self {
        Self(Zeroizing::new(rand::random()))
    }
}

impl EnrollmentCheck for FollowEnrollments {
    fn current<'a>(
        &'a self,
        conn: &'a mut PgConnection,
        device: DeviceId,
        (now, expected): (DateTime<Utc>, Option<Enrollment>),
    ) -> Pin<Box<dyn Future<Output = EnrollmentResult> + Send + 'a>> {
        Box::pin(async move {
            match devices::lock_metrics_source(conn, device).await {
                Ok(MetricsSource::Daemon) => {}
                Ok(_) | Err(devices::Error::NotFound(_)) => return Ok(None),
                Err(devices::Error::Database(error)) => return Err(error),
                Err(_) => {
                    return Err(sqlx::Error::Protocol(
                        "could not lock device enrollment".to_owned(),
                    ));
                }
            }
            let Some((digest, expires)) = follow_enrollment(conn, device, now).await? else {
                return Ok(None);
            };
            let Some(signer) = device_key::store::confirmed(&mut *conn, device).await? else {
                return Ok(None);
            };
            let digest = Zeroizing::new(digest);
            let mut hmac = Hmac::<Sha256>::new_from_slice(self.0.as_slice()).expect("HMAC key");
            hmac.update(b"anima:hosting:follow-enrollment:v1\0");
            hmac.update(Uuid::from(device).as_bytes());
            hmac.update(&digest);
            hmac.update(signer.id().as_str().as_bytes());
            let enrollment = Enrollment::verified(hmac.finalize().into_bytes().into());
            Ok(expected
                .is_none_or(|old| old == enrollment)
                .then_some((enrollment, expires)))
        })
    }
}

/// Reads the exact current enrollment under the same lock as W7 confirmation and renewal.
async fn follow_enrollment(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Option<(Vec<u8>, DateTime<Utc>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT token_sha256, expires_at FROM metrics.daemons
         WHERE device_id = $1 AND expires_at > $2 FOR UPDATE",
    )
    .bind(device)
    .bind(now)
    .fetch_optional(conn)
    .await
}
