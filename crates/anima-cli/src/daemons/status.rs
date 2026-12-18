//! `anima daemon status` (MET-018, R-122, R-364, R-897).

use super::documents::{DaemonStatus, daemon_status};
use crate::devices::get::resolve;
use crate::failure::{Failure, Hint};
use crate::invocation::Invocation;
use crate::output::text::enum_name;
use crate::output::{Cell, Table, Tone};

#[derive(Debug, clap::Args)]
pub struct StatusArgs {
    /// The device's ID or its exact name.
    device: String,
}

impl StatusArgs {
    /// Prints the metrics source, whether it is stale, the daemon's version and when the last
    /// reading came in.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = resolve(&hub, &self.device).await?;
        let device = hub
            .run::<DaemonStatus>(daemon_status::Variables { id: id.clone() })
            .await?
            .device
            .ok_or_else(|| Failure::NotFound {
                message: format!("No device has the ID {id}."),
                hint: Some(Hint::run("anima device list")),
            })?;
        invocation.output.data(&device, table)
    }
}

fn table(device: &daemon_status::DaemonStatusDevice) -> Table {
    let source = enum_name(&device.metrics_source);
    let state = match (source.as_str(), device.metrics_stale) {
        ("DAEMON", true) => Cell::toned("stale: no batch in the last 30 seconds", Tone::Bad),
        ("DAEMON", false) => Cell::toned("reporting", Tone::Good),
        _ => Cell::toned("no daemon", Tone::Muted),
    };
    let mut table = Table::record();
    table.pair("Device", device.name.as_str());
    table.pair("Metrics source", source.as_str());
    table.pair("Daemon", state);
    if source == "DAEMON" {
        let build = device.daemon_build.as_ref().map(|b| super::build::Build {
            version_known: b.version_known,
            commit: b.commit.as_deref(),
            architecture: &b.architecture,
            updater: enum_name(&b.updater),
        });
        super::build::rows(&mut table, device.daemon_version.as_deref(), build.as_ref());
    } else {
        table.pair("Daemon version", "-");
    }
    if let Some(need) = &device.daemon_need {
        let words = super::need::need_words(&enum_name(need));
        table.pair("Daemon needs", Cell::toned(words, Tone::Bad));
    }
    table.pair(
        "Last reading",
        device
            .readings
            .as_ref()
            .map_or("-", |readings| readings.at.as_str()),
    );
    table
}
