//! The loader of `Device.work` (USE-004, ROU-006, R-NEW-w5workread), over the port that the work
//! domain fills at wiring.

use std::{collections::HashMap, sync::Arc};

use async_graphql::dataloader::{DataLoader, Loader};

use crate::{
    fleet::devices::{DeviceWork, WorkStates, WorkUnreadable},
    ids::DeviceId,
};

pub struct WorkOf(Arc<dyn WorkStates>);

impl Loader<DeviceId> for WorkOf {
    type Value = DeviceWork;
    type Error = WorkUnreadable;

    async fn load(&self, keys: &[DeviceId]) -> Result<HashMap<DeviceId, DeviceWork>, Self::Error> {
        self.0.work_of(keys).await
    }
}

/// The loader behind `Device.work`: one read of the work state per batch, no cache.
#[must_use]
pub fn work_loader(states: Arc<dyn WorkStates>) -> DataLoader<WorkOf> {
    DataLoader::new(WorkOf(states), tokio::spawn)
}
