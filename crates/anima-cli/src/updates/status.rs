//! `anima update status` (ROL-006, ROL-046, ROL-051; K8 Section 8.4).

use super::documents::{DeviceUpdateStatus, UpdateStatus, device_update_status, update_status};
use crate::devices::get::resolve;
use crate::failure::{Failure, Hint};
use crate::invocation::Invocation;
use crate::output::text::enum_name;
use crate::output::{Cell, Table, Tone};

#[derive(Debug, clap::Args)]
pub struct StatusArgs {
    /// A device's ID or its exact name: show the update of its daemon only.
    device: Option<String>,
}

impl StatusArgs {
    /// Prints the Updates group, or the update of one device.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let Some(device) = self.device else {
            let updates = hub
                .run::<UpdateStatus>(update_status::Variables {})
                .await?
                .updates;
            return invocation.output.data(&updates, group_table);
        };
        let id = resolve(&hub, &device).await?;
        let device = hub
            .run::<DeviceUpdateStatus>(device_update_status::Variables { id: id.clone() })
            .await?
            .device
            .ok_or_else(|| Failure::NotFound {
                message: format!("No device has the ID {id}."),
                hint: Some(Hint::run("anima device list")),
            })?;
        invocation.output.data(&device, device_table)
    }
}

/// The words of a K1 `DeviceUpdateState` (K8 Section 8.4).
#[must_use]
pub fn state_words(name: &str) -> (&'static str, Tone) {
    match name {
        "ENROL_AGAIN" => ("enrol again: the daemon token ended", Tone::Bad),
        "UPDATED_WITH_ANIMA_OS" => ("updated with Anima OS", Tone::Muted),
        "MANUAL_INSTALLATION" => ("needs a manual installation", Tone::Muted),
        "SET_OFF" => ("updates set off at the machine", Tone::Muted),
        "HELD" => ("held by the operator", Tone::Muted),
        "REFUSED" => ("refused the release", Tone::Bad),
        "ROLLED_BACK" => ("rolled back", Tone::Bad),
        "NOT_CONNECTED" => ("waiting: not connected", Tone::Bad),
        "UPDATING" => ("updating", Tone::Good),
        "CHECKING" => ("checking the new version", Tone::Good),
        "WAITING_FOR_STEP" => ("waiting for its step", Tone::Muted),
        "AVAILABLE" => ("update available", Tone::Good),
        "UP_TO_DATE" => ("up to date", Tone::Good),
        _ => ("a state that this version does not know", Tone::Muted),
    }
}

fn device_table(device: &device_update_status::DeviceUpdateStatusDevice) -> Table {
    let mut table = Table::record();
    table.pair("Device", device.name.as_str());
    let Some(update) = &device.update else {
        table.pair("Update", Cell::toned("no daemon", Tone::Muted));
        return table;
    };
    let (words, tone) = state_words(&enum_name(&update.state));
    table.pair("Update", Cell::toned(words, tone));
    if let Some(cause) = &update.cause {
        table.pair("Cause", enum_name(cause).as_str());
    }
    table.pair("Told", update.told.as_deref().unwrap_or("-"));
    table.pair("Available", update.available.as_deref().unwrap_or("-"));
    let tries = update
        .tries
        .map_or_else(|| "-".to_owned(), |tries| tries.to_string());
    table.pair("Tries", tries.as_str());
    table.pair("Held", if update.held { "yes" } else { "no" });
    table
}

fn group_table(updates: &update_status::UpdateStatusUpdates) -> Table {
    let mut table = Table::record();
    table.pair("Hub version", updates.hub_version.as_deref().unwrap_or("-"));
    for release in &updates.releases {
        let restore = if release.restore_needed {
            " (restore needed)"
        } else {
            ""
        };
        let text = format!("{} {}{restore}", release.target, release.version);
        table.pair("Release", text.as_str());
    }
    for count in &updates.versions_in_use {
        let version = count.version.as_deref().unwrap_or("unknown");
        table.pair(
            "In use",
            format!("{version}: {} machines", count.machines).as_str(),
        );
    }
    let setting = &updates.setting;
    let off = enum_name(&setting.automatically) == "OFF";
    match &updates.rollout {
        Some(rollout) => {
            table.pair("Rollout", rollout_words(rollout).as_str());
            if let Some(device) = &rollout.stopped_for {
                table.pair("Stopped for", Cell::toned(device.as_str(), Tone::Bad));
            }
            // OD-W74: "Off" holds an open automatic rollout; a started step ends as it would.
            if off && rollout.automatic && enum_name(&rollout.state) == "RUNNING" {
                let held = "held: no new step starts while Update automatically is off";
                table.pair("Next step", Cell::toned(held, Tone::Muted));
            }
        }
        None => table.pair("Rollout", "none"),
    }
    table.pair(
        "Automatically",
        enum_name(&setting.automatically).to_lowercase().as_str(),
    );
    let window = setting
        .window
        .as_ref()
        .map_or_else(|| "any time".to_owned(), window_words);
    table.pair("Window", window.as_str());
    host_rows(&mut table, updates.release_host.as_ref());
    table
}

/// The newest read of the release host, and each release of a machine that the host does not
/// have (R-908 item 3).
fn host_rows(table: &mut Table, host: Option<&update_status::UpdateStatusUpdatesReleaseHost>) {
    let Some(read) = host else {
        table.pair("Release host", "-");
        return;
    };
    let words = match &read.fault {
        Some(fault) => format!("{}: {}", read.at, enum_name(fault).to_lowercase()),
        None => format!("{}: good", read.at),
    };
    table.pair("Release host", words.as_str());
    for missing in &read.missing {
        let text = format!("{} {}", missing.target, missing.version);
        table.pair("Missing on host", Cell::toned(text.as_str(), Tone::Bad));
    }
}

fn rollout_words(rollout: &update_status::UpdateStatusUpdatesRollout) -> String {
    let how = if rollout.automatic {
        "automatic"
    } else {
        "started by a person"
    };
    let started = rollout
        .steps
        .iter()
        .filter(|step| step.started_at.is_some())
        .count();
    format!(
        "{} {}, {how}, step {started} of {} ({})",
        rollout.version,
        enum_name(&rollout.state).to_lowercase(),
        rollout.steps.len(),
        rollout.id,
    )
}

fn window_words(window: &update_status::UpdateStatusUpdatesSettingWindow) -> String {
    let days: Vec<String> = window
        .days
        .iter()
        .map(|day| enum_name(day).to_lowercase())
        .collect();
    format!(
        "{} from {} for {} hours ({})",
        days.join(","),
        window.start,
        window.hours,
        window.time_zone
    )
}
