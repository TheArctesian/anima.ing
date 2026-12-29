//! The loaders of the schema (R-014, API-005), registered once by `build_schema`.

use std::sync::Arc;

use sqlx::PgPool;

use super::{BATCH_WINDOW, Builder};
use crate::{
    clock::Clock,
    fleet::{checks, devices, machine_checks, notifications, os_updates, rollout, trust},
    work::{jobs, projects},
};

/// The devices loaders (R-014), with the devices fields that join checks and metrics
/// (API-005).
pub(super) fn with_devices_loaders(
    builder: Builder,
    pool: &PgPool,
    clock: &Arc<dyn Clock>,
) -> Builder {
    builder
        .data(devices::graphql::site_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::devices_by_site_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::credential_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::rdp_credential_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::vnc_credential_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(
            devices::graphql::screen_sharing::vnc_credential_source_loader(pool.clone())
                .delay(BATCH_WINDOW),
        )
        .data(
            devices::graphql::screen_sharing::screen_sharing_setup_loader(pool.clone())
                .delay(BATCH_WINDOW),
        )
        .data(devices::graphql::keep_awake::keep_awake_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::device_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::web_interfaces_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::web_interface_suggestions_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::status_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::uptime_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::checks_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::resolved_ip_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::readings_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::gpus_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::batteries_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::stale_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::daemon_version_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::daemon_build_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::daemon_need_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(
            rollout::graphql::device_update_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW),
        )
        .data(os_updates::graphql::reports_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(machine_checks::graphql::reports_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(
            devices::graphql::work_loader(Arc::new(jobs::MachineWork::new(
                pool.clone(),
                clock.clone(),
            )))
            .delay(BATCH_WINDOW),
        )
}

/// The loaders of the checks, notifications, trust and projects fields (API-005).
pub(super) fn with_field_loaders(
    builder: Builder,
    pool: &PgPool,
    clock: &Arc<dyn Clock>,
) -> Builder {
    builder
        .data(checks::graphql::check_status_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW))
        .data(checks::graphql::last_heartbeat_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(checks::graphql::heartbeats_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(checks::graphql::recent_beats_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(checks::graphql::check_uptime_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW))
        .data(checks::graphql::check_notifications_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(notifications::graphql::last_delivery_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(trust::graphql::host_key_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(trust::graphql::server_certificate_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(projects::graphql::preview_loader(pool.clone()).delay(BATCH_WINDOW))
}
