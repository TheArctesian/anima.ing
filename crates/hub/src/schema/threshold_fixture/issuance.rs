//! Wires exact grant issuance through the Metrics-owned fixture profile lock.

use std::sync::Arc;

use sqlx::PgConnection;

use crate::{
    fleet::{
        access::device_threshold::{ThresholdProfileAdmission, ThresholdProfileBinding},
        metrics::{self, lock_fixture_profile},
    },
    ids::DeviceId,
};

struct Admission;

#[async_graphql::async_trait::async_trait]
impl ThresholdProfileAdmission for Admission {
    async fn lock_current_profile(
        &self,
        conn: &mut PgConnection,
        device: DeviceId,
    ) -> Result<Option<ThresholdProfileBinding>, sqlx::Error> {
        let profile = lock_fixture_profile(conn, device)
            .await
            .map_err(|error| match error {
                metrics::Error::Database(database) => database,
                _ => sqlx::Error::Protocol("invalid threshold fixture profile".into()),
            })?;
        Ok(profile.map(|profile| ThresholdProfileBinding {
            generation: profile.generation,
            expires_at: profile.token_expires,
        }))
    }
}

pub(crate) fn issuer() -> Arc<dyn ThresholdProfileAdmission> {
    Arc::new(Admission)
}
