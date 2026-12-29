//! The rows of "Check this machine" in `anima device get` (AOS-048): a count of each state, and a
//! row for each check that is not OK. The hub gives the words and the links.

use serde_json::{Value, json};

use crate::devices::documents::device_get::DeviceGetDevice;
use crate::devices::documents::device_machine_check::{self, MachineCheckResultState as State};
use crate::hub::{Hub, HubError};
use crate::output::text::enum_name;
use crate::output::{Cell, Table, Tone};

pub type Report = device_machine_check::DeviceMachineCheckDeviceMachineCheck;

/// The checks of `device`. Sends no request for a device that is not Anima OS: only that has them.
///
/// # Errors
/// The hub's refusal.
pub async fn read(hub: &Hub, device: &DeviceGetDevice) -> Result<Option<Report>, HubError> {
    let anima_os = device
        .daemon_build
        .as_ref()
        .is_some_and(|build| enum_name(&build.updater) == "ANIMA_OS");
    if !anima_os {
        return Ok(None);
    }
    hub.read_machine_check(device.id.clone()).await
}

/// `device`, a serialised K1 `Device`, with its `machineCheck`.
#[must_use]
pub fn with_checks(mut device: Value, report: Option<&Report>) -> Value {
    device["machineCheck"] = json!(report);
    device
}

pub fn rows(table: &mut Table, report: Option<&Report>) {
    let Some(report) = report else {
        return;
    };
    let at = &report.checked_at;
    if report.out_of_date {
        let text = format!("out of date, last checked {at}");
        table.pair("Machine check", Cell::toned(&text, Tone::Warning));
        return;
    }
    let healthy = report
        .checks
        .iter()
        .filter(|check| matches!(check.state, State::OK))
        .count();
    let total = report.checks.len();
    table.pair(
        "Machine check",
        format!("{healthy} of {total} OK, checked {at}"),
    );
    for check in &report.checks {
        let (state, tone) = match &check.state {
            State::OK => continue,
            State::PROBLEM => ("problem", Tone::Bad),
            State::COULD_NOT_CHECK => ("could not check", Tone::Warning),
            State::OUT_OF_DATE => ("out of date", Tone::Warning),
            State::UNKNOWN | State::Other(_) => ("unknown", Tone::Warning),
        };
        let text = check
            .help
            .as_ref()
            .map_or_else(|| state.to_owned(), |help| format!("{state}, {help}"));
        table.pair(&check.title, Cell::toned(&text, tone));
    }
}
