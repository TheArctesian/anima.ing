//! The reports of the updater of Anima OS (R-905, AOS-034): the OS devices of the fleet with their
//! releases, and the update history of one device. The command and the read-only MCP tools use
//! the same reads.

use graphql_client::GraphQLQuery;

use crate::{
    failure::{Failure, Hint},
    hub::{Hub, scalars::DateTime},
    output::{Cell, Table, Tone, text::enum_name},
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/os_update/reports.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct OsUpdateFleet;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/os_update/reports.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct DeviceOsUpdateHistory;

/// The newest entries of a history that one read shows.
pub const HISTORY_ENTRIES: i64 = 20;

/// The OS devices of the fleet.
///
/// # Errors
/// The hub's refusal.
pub async fn fleet(hub: &Hub) -> Result<os_update_fleet::OsUpdateFleetOsUpdateFleet, Failure> {
    Ok(hub
        .run::<OsUpdateFleet>(os_update_fleet::Variables)
        .await?
        .os_update_fleet)
}

/// The newest `first` entries of the update history of the device `id`.
///
/// # Errors
/// [`Failure::NotFound`] when no device has the ID; the hub's refusal.
pub async fn history(
    hub: &Hub,
    id: String,
    first: i64,
) -> Result<device_os_update_history::DeviceOsUpdateHistoryDevice, Failure> {
    hub.run::<DeviceOsUpdateHistory>(device_os_update_history::Variables {
        id: id.clone(),
        first,
    })
    .await?
    .device
    .ok_or_else(|| Failure::NotFound {
        message: format!("No device has the ID {id}."),
        hint: Some(Hint::run("anima device list")),
    })
}

/// The fleet as a table, one row for each device (AOS-034).
#[must_use]
pub fn fleet_table(fleet: &os_update_fleet::OsUpdateFleetOsUpdateFleet) -> Table {
    let mut table = Table::new(vec![
        "NAME",
        "RELEASE",
        "WAITING",
        "CHANNEL",
        "BOOT",
        "AUTOMATIC",
        "LAST CHECK",
        "ID",
    ]);
    for device in &fleet.devices {
        let Some(report) = &device.os_update else {
            continue;
        };
        let release = report.release.as_deref().unwrap_or("-");
        let oldest = fleet.oldest_release.as_deref() == Some(release);
        let automatic = report
            .unattended
            .as_ref()
            .map_or("-", |u| if u.enabled { "on" } else { "off" });
        table.row(vec![
            Cell::new(&device.name),
            if oldest {
                Cell::toned(&format!("{release} (oldest)"), Tone::Warning)
            } else {
                Cell::new(release)
            },
            Cell::new(report.staged.as_deref().unwrap_or("-")),
            Cell::new(
                &report
                    .channel
                    .as_ref()
                    .map_or_else(|| "-".to_owned(), enum_name),
            ),
            boot(
                &enum_name(&report.boot),
                device.expected_offline_until.as_ref(),
            ),
            Cell::new(automatic),
            Cell::new(report.checked_at.as_deref().unwrap_or("not checked yet")),
            Cell::new(&device.id),
        ]);
    }
    table
}

/// The boot state, or Expected offline with its deadline while the device restarts (AOS-046).
#[must_use]
pub fn boot(state: &str, expected_offline_until: Option<&DateTime>) -> Cell {
    match expected_offline_until {
        Some(until) => Cell::toned(&format!("Expected offline until {until}"), Tone::Muted),
        None if state == "CURRENT" => Cell::new("current"),
        None if state == "FALLBACK" => Cell::toned("fallback", Tone::Warning),
        None => Cell::toned("unknown", Tone::Bad),
    }
}

/// The history as a table, newest first (AOS-034).
#[must_use]
pub fn history_table(device: &device_os_update_history::DeviceOsUpdateHistoryDevice) -> Table {
    let mut table = Table::new(vec!["AT", "RELEASE", "RESULT", "BEFORE", "RECORDED"]);
    for entry in &device.os_update_history {
        let result = enum_name(&entry.result);
        let tone = if result == "CURRENT" {
            Tone::Good
        } else {
            Tone::Bad
        };
        table.row(vec![
            Cell::new(&entry.at),
            Cell::new(&entry.version),
            Cell::toned(&result.to_lowercase().replace('_', " "), tone),
            Cell::new(entry.previous.as_deref().unwrap_or("-")),
            Cell::new(&entry.recorded_at),
        ]);
    }
    table
}
