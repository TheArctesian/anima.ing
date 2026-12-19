//! `Device.storage`: the drives and mounts of one device, with the daemon's newest report and the
//! operator's folder choice (MET-026, MET-029, WS-04).

use std::sync::Arc;

use async_graphql::{Context, Result};
use sqlx::PgPool;

use crate::{
    api_errors::{internal, schema_dependency},
    clock::Clock,
    fleet::{
        devices::{Device, MetricsSource},
        metrics::{self, Storage},
    },
};

/// The storage of `device` at the hub's clock.
pub(super) async fn storage(ctx: &Context<'_>, device: &Device) -> Result<Storage> {
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let mut storage = metrics::storage(schema_dependency::<PgPool>(ctx)?, device.id, now)
        .await
        .map_err(internal)?;
    if device.metrics_source == MetricsSource::Daemon
        && let Some(feed) = ctx.data_opt::<metrics::Feed>()
    {
        storage.report = feed.report(device.id, now);
    }
    if ["folderIds", "savedFolderIds", "folderPaths"]
        .iter()
        .any(|name| ctx.look_ahead().field(name).exists())
    {
        let prefs =
            crate::fleet::devices::folders::read(schema_dependency::<PgPool>(ctx)?, device.id)
                .await
                .map_err(internal)?;
        storage.folder_ids = (!prefs.selected.is_empty()).then_some(prefs.selected);
        storage.saved_folder_ids = storage.folder_ids.clone();
        if prefs.paused {
            storage.folder_ids = Some(vec![]);
        }
        storage.folder_paths = prefs.paths;
    }
    Ok(storage)
}
