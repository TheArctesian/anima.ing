//! The work state of each device from the work route, for `Device.work` (USE-004, ROU-006, R-NEW-w5workread).

use std::{collections::HashMap, sync::Arc};

use async_graphql::dataloader::{DataLoader, Loader};
use sqlx::PgPool;

use crate::{
    clock::Clock,
    ids::DeviceId,
    work::jobs::{self, Error, graphql::DeviceWork},
};

/// A device whose machine the hub holds no work state for has no entry.
pub struct WorkOf {
    db: PgPool,
    clock: Arc<dyn Clock>,
}

impl Loader<DeviceId> for WorkOf {
    type Value = DeviceWork;
    type Error = Arc<Error>;

    async fn load(&self, keys: &[DeviceId]) -> Result<HashMap<DeviceId, DeviceWork>, Self::Error> {
        let now = self.clock.now();
        let mut machines = jobs::machines(&self.db).await.map_err(Arc::new)?;
        Ok(keys
            .iter()
            .filter_map(|device| {
                let machine = machines.remove(device)?;
                Some((*device, DeviceWork::of(&machine, now)))
            })
            .collect())
    }
}

/// The loader behind `Device.work`: one `jobs::machines` call per batch, no cache.
#[must_use]
pub fn work_loader(pool: PgPool, clock: Arc<dyn Clock>) -> DataLoader<WorkOf> {
    DataLoader::new(WorkOf { db: pool, clock }, tokio::spawn)
}
