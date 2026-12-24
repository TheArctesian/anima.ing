//! The loader behind `Device.update`: for a batch of devices, one read of the releases and the
//! rollouts, one query of the machines and one of the daemon tokens (API-005).

use std::{collections::HashMap, sync::Arc};

use async_graphql::dataloader::{DataLoader, Loader};
use sqlx::PgPool;

use super::{failed, read, store, types::DeviceUpdate};
use crate::{api_errors::internal, clock::Clock, fleet::metrics, ids::DeviceId};

pub struct DeviceUpdates {
    db: PgPool,
    clock: Arc<dyn Clock>,
}

impl Loader<DeviceId> for DeviceUpdates {
    type Value = DeviceUpdate;
    type Error = async_graphql::Error;

    async fn load(
        &self,
        keys: &[DeviceId],
    ) -> Result<HashMap<DeviceId, DeviceUpdate>, Self::Error> {
        let now = self.clock.now();
        let fleet = read::Fleet::read(&self.db).await.map_err(failed)?;
        let recorded: HashMap<DeviceId, store::Recorded> = store::machines_of(&self.db, keys)
            .await
            .map_err(failed)?
            .into_iter()
            .map(|machine| (machine.device, machine))
            .collect();
        let ended = metrics::ended_daemon_tokens(&self.db, keys, now)
            .await
            .map_err(internal)?;
        Ok(keys
            .iter()
            .map(|&device| {
                let facts = (recorded.get(&device), ended.contains(&device));
                (device, read::device_update(device, facts, &fleet, now))
            })
            .collect())
    }
}

/// The loader behind `Device.update` (API-005).
#[must_use]
pub fn device_update_loader(db: PgPool, clock: Arc<dyn Clock>) -> DataLoader<DeviceUpdates> {
    DataLoader::new(DeviceUpdates { db, clock }, tokio::spawn)
}
