pub mod battery;
pub mod machine_check;

use super::documents::{device_get, device_list};
use super::list::{Query, fetch};
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::text::{enum_name, shell_word};
use crate::output::{Cell, Table, Tone};
use crate::paging::MAX_PAGE;

#[derive(Debug, clap::Args)]
pub struct GetArgs {
    /// The device's ID or its exact name.
    device: String,
}

impl GetArgs {
    /// Prints the device as label and value lines or, with `--json`, as the K1 `Device`.
    ///
    /// # Errors
    /// [`Failure::NotFound`] when no device has the ID or name; [`Failure::Usage`] when more
    /// than one device has the name; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = resolve(&hub, &self.device).await?;
        let answer = hub
            .read_device(device_get::Variables { id: id.clone() })
            .await?;
        let device = answer.device.ok_or_else(|| Failure::NotFound {
            message: format!("No device has the ID {id}."),
            hint: Some(Hint::run("anima device list")),
        })?;
        let names: Vec<&str> = device.batteries.iter().map(|b| b.name.as_str()).collect();
        let charges = battery::charges(&hub, &id, &names).await?;
        let serialised = serde_json::to_value(&device).map_err(|error| Failure::Write {
            reason: error.to_string(),
        })?;
        let checks = machine_check::read(&hub, &device).await?;
        let shown = machine_check::with_checks(
            battery::with_charges(serialised, &charges),
            checks.as_ref(),
        );
        invocation
            .output
            .data(&shown, |_| table(&device, &charges, checks.as_ref()))
    }
}

/// The ID `device` names: an ID as it is, or the one device with exactly that name.
///
/// # Errors
/// [`Failure::NotFound`] when no device has the name; [`Failure::Usage`], listing them, when
/// more than one has it.
pub async fn resolve(hub: &Hub, device: &str) -> Result<String, Failure> {
    if uuid::Uuid::parse_str(device).is_ok() {
        return Ok(device.to_owned());
    }
    // The hub's name filter is a substring in any case; only an exact match counts.
    let query = Query {
        filter: device_list::DeviceFilter {
            name: Some(device.to_owned()),
            status: None,
            tags: None,
            site_id: None,
        },
        sort: device_list::DeviceSort::NAME,
        first: MAX_PAGE,
    };
    let candidates = fetch(hub, &query, None, true).await?;
    let mut matches: Vec<_> = candidates
        .edges
        .into_iter()
        .map(|edge| edge.node)
        .filter(|node| node.name == device)
        .collect();
    match matches.len() {
        0 => Err(Failure::NotFound {
            message: format!("No device is named {device}."),
            hint: Some(Hint::run(format!(
                "anima device list --name {}",
                shell_word(device)
            ))),
        }),
        1 => Ok(matches.remove(0).id),
        count => {
            let listed: Vec<String> = matches
                .iter()
                .map(|node| format!("{} (site {})", node.id, node.site.name))
                .collect();
            Err(Failure::Usage {
                message: format!(
                    "{count} devices are named {device}: {}. Give the ID.",
                    listed.join(", ")
                ),
                hint: Some(Hint::run(format!(
                    "anima device get {}",
                    shell_word(&matches[0].id)
                ))),
            })
        }
    }
}

fn table(
    device: &device_get::DeviceGetDevice,
    charges: &[Option<f64>],
    checks: Option<&machine_check::Report>,
) -> Table {
    let mut table = Table::record();
    table.pair("Name", device.name.as_str());
    table.pair("ID", device.id.as_str());
    table.pair("Status", Cell::status(&enum_name(&device.status)));
    table.pair("Site", device.site.name.as_str());
    table.pair("Host", device.host.as_str());
    table.pair("IP", device.ip.as_deref().unwrap_or("-"));
    table.pair("Kind", device.kind.as_str());
    table.pair("OS", system(device));
    table.pair("Tags", device.tags.join(", "));
    table.pair("Maintenance", if device.maintenance { "on" } else { "off" });
    access_rows(&mut table, device);
    table.pair("Metrics", enum_name(&device.metrics_source));
    if enum_name(&device.metrics_source) == "DAEMON" {
        let build = device
            .daemon_build
            .as_ref()
            .map(|b| crate::daemons::build::Build {
                version_known: b.version_known,
                commit: b.commit.as_deref(),
                architecture: &b.architecture,
                updater: enum_name(&b.updater),
            });
        crate::daemons::build::rows(&mut table, device.daemon_version.as_deref(), build.as_ref());
    }
    os_update_rows(&mut table, device);
    machine_check::rows(&mut table, checks);
    if let Some(need) = &device.daemon_need {
        let words = crate::daemons::need::need_words(&enum_name(need));
        table.pair("Daemon needs", Cell::toned(words, Tone::Bad));
    }
    for key in &device.device_keys {
        let state = enum_name(&key.state).to_lowercase();
        table.pair("Device key", format!("{} ({state})", key.key_id));
    }
    if let Some(work) = &device.work {
        table.pair("Takes work", work_words(work));
    }
    let awake = super::keep_awake::Setting::from(&device.keep_awake);
    table.pair("Keep awake", awake.words());
    table.pair(
        "Uptime 24 h",
        device
            .uptime
            .map_or_else(|| "-".to_owned(), |ratio| format!("{:.2} %", ratio * 100.0)),
    );
    battery::rows(&mut table, &device.batteries, charges);
    for check in &device.checks {
        let label = format!("Check {} ({})", check.name, enum_name(&check.type_));
        let status = if check.paused {
            "PAUSED".to_owned()
        } else {
            enum_name(&check.status)
        };
        table.pair(&label, Cell::status(&status));
    }
    table.pair("Updated", device.updated_at.as_str());
    table
}

/// The boot state of the device's Anima OS, or Expected offline with its deadline while it
/// restarts, and its releases (AOS-046, R-905).
fn os_update_rows(table: &mut Table, device: &device_get::DeviceGetDevice) {
    let Some(report) = &device.os_update else {
        return;
    };
    let until = device.expected_offline_until.as_ref();
    table.pair(
        "Boot",
        super::os_update::reports::boot(&enum_name(&report.boot), until),
    );
    table.pair("OS release", report.release.as_deref().unwrap_or("-"));
    if let Some(staged) = &report.staged {
        table.pair("Waiting release", staged.as_str());
    }
    if let Some(unattended) = &report.unattended {
        table.pair("Automatic", if unattended.enabled { "on" } else { "off" });
    }
}

/// The SSH, RDP and VNC rows, the SSH host key when the hub has one, and the MAC address with
/// where it came from: typed or reported (RA-075).
fn access_rows(table: &mut Table, device: &device_get::DeviceGetDevice) {
    table.pair(
        "SSH",
        access(
            device.ssh.enabled,
            device.ssh.port,
            device.ssh.credential_stored,
        ),
    );
    table.pair(
        "RDP",
        access(
            device.rdp.enabled,
            device.rdp.port,
            device.rdp.credential_stored,
        ),
    );
    table.pair(
        "VNC",
        access(
            device.vnc.enabled,
            device.vnc.port,
            device.vnc.credential_stored,
        ),
    );
    table.pair("Quality", enum_name(&device.quality_preset).to_lowercase());
    if let Some(key) = &device.ssh.host_key {
        table.pair(
            "Host key",
            format!("{} {}", key.algorithm, key.fingerprint_sha256),
        );
    }
    if let Some(mac) = &device.mac_address {
        let source = device
            .mac_address_source
            .as_ref()
            .map_or_else(String::new, |source| {
                format!(" ({})", enum_name(source).to_lowercase())
            });
        table.pair("Wake-on-LAN", format!("{mac}{source}"));
    }
}

fn system(device: &device_get::DeviceGetDevice) -> String {
    let os = enum_name(&device.os);
    match &device.distribution {
        Some(distribution) => format!("{os} ({distribution})"),
        None => os,
    }
}

fn access(enabled: bool, port: i64, credential_stored: bool) -> String {
    if !enabled {
        return "off".to_owned();
    }
    let credential = if credential_stored {
        "credential stored"
    } else {
        "no credential"
    };
    format!("port {port}, {credential}")
}

/// The switch "takes work" in words: the machine wins over the hub (USE-004).
fn work_words(work: &device_get::DeviceGetDeviceWork) -> String {
    let state = if !work.on_at_machine {
        "off at the machine".to_owned()
    } else if !work.on_in_hub {
        "off in the hub".to_owned()
    } else if let Some(until) = &work.held_off_until {
        format!("held off after failed work until {until}")
    } else {
        "on".to_owned()
    };
    if work.excluded {
        format!("{state}; only work that names it")
    } else {
        state
    }
}
