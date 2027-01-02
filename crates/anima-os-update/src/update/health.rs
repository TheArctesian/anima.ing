//! Decide from local facts whether the booted candidate is good, then keep it (OS3-R15).
#[cfg(test)]
mod tests;

use crate::{Error, Result, boot, command, quarantine, state};
use anima_os_maintenance::Admission;
use serde_json::{Value, json};
use std::{path::Path, time::Duration};

/// The hub daemon may wait for the network or retry the hub; it must not have failed.
const DAEMON: &str = "anima-daemon";
const ENROLLMENT: &str = "/var/lib/anima-daemon/daemon.json";

/// Units whose state proves the local system. Wi-Fi hardware and the hub are not such proof.
fn units(enrolled: bool) -> Vec<&'static str> {
    let mut units = vec!["NetworkManager", "display-manager"];
    if enrolled {
        units.push(DAEMON);
    }
    units
}

fn proves_health(unit: &str, state: &str) -> bool {
    let state = state.trim();
    if unit == DAEMON {
        state != "failed"
    } else {
        state == "active"
    }
}

/// The viewer on the physical screen writes this record after it connects to the X server.
const SCREEN: &str = "/run/anima-console/physical.json";

/// The desktop runs in this start. The display manager is `active` before its X server works, and
/// again at each attempt, so its state alone does not prove a desktop.
fn proves_desktop(record: &str, boot: &str, runs: impl Fn(u64) -> bool) -> bool {
    serde_json::from_str::<Value>(record)
        .is_ok_and(|record| record["bootId"] == boot && record["pid"].as_u64().is_some_and(runs))
}

/// The gate tries the local checks again each 30 s for up to 10 minutes (AOS-026); only a failure
/// at the end of that window counts as a failed start.
const INTERVAL: Duration = Duration::from_secs(30);
const ATTEMPTS: u32 = 21;
/// A candidate that did not start twice, with its boot counter untouched, is not tried again.
const INTERRUPTED_LIMIT: u64 = 2;
const HOSTING: &str = "/persist/anima-applications/settings.json";
const DOCKER: &str = "/run/current-system/sw/bin/docker";

pub async fn run() -> Result<Value> {
    record_start();
    let mut pending = state::read()?;
    let current = boot::current()?;
    if pending["phase"] == "current" && pending["system"] == current.as_str() {
        // A power loss after the durable steps leaves the counted entry unblessed.
        boot::bless().await?;
        return Ok(pending);
    }
    if pending["phase"] == "staged" {
        if let Err(error) = stage_here(&pending, &current).await {
            eprintln!("anima-os-update: the staged update is not on this boot partition: {error}");
        }
        return Ok(pending);
    }
    if pending["phase"] != "booting" {
        return Ok(pending);
    }
    if pending["system"] != current {
        let _admission = Admission::configuration()?;
        return returned(pending, &current).await;
    }
    retry(ATTEMPTS, INTERVAL, local_checks, tokio::time::sleep).await?;
    let _admission = Admission::configuration()?;
    boot::check_current(&current)?;
    boot::profile(&current).await?;
    boot::pin("current", &current)?;
    pending["phase"] = json!("current");
    pending["collect"] = json!(true);
    if let Some(fields) = pending.as_object_mut() {
        fields.remove("interrupted");
    }
    state::save(&pending)?;
    // Bless last: until here a failure leaves the counter running, so the boot can fall back.
    boot::bless().await?;
    Ok(pending)
}

/// An update that was staged while the other of two drives held `/boot` has no entry on this one
/// (OS3-R42). Without it the update could neither start nor make room for a newer one.
async fn stage_here(pending: &Value, current: &str) -> Result<()> {
    if boot::candidate_untried()
        || pending["previous"] != current
        || !boot::copy::mirrored().await?
    {
        return Ok(());
    }
    let _admission = Admission::configuration()?;
    boot::stage(super::system_of(pending, "system")?).await?;
    Ok(())
}

/// The previous system started although an activation was sent. With the candidate's boot
/// counter untouched the switch never happened (a power loss before it): keep the update staged
/// once. Otherwise the candidate fell back: it is quarantined from automatic retry.
async fn returned(mut pending: Value, current: &str) -> Result<Value> {
    boot::check_rollback(current)?;
    boot::profile(current).await?;
    let interrupted = pending["interrupted"].as_u64().unwrap_or(0) + 1;
    let untried = boot::candidate_untried();
    pending["phase"] = if untried && interrupted < INTERRUPTED_LIMIT {
        pending["interrupted"] = json!(interrupted);
        json!("staged")
    } else {
        if let Some(version) = pending["version"].as_str() {
            quarantine::add(version)?;
        }
        if let Some(fields) = pending.as_object_mut() {
            fields.remove("interrupted");
        }
        json!("rolled-back")
    };
    state::save(&pending)?;
    boot::select("anima-current.conf").await?;
    Ok(pending)
}

/// The drain record is a report: an error in it never decides the health of the start.
fn record_start() {
    let started = anima_os_maintenance::recovery::boot_id().and_then(|boot| {
        anima_os_maintenance::drain_record::after_start(
            boot,
            anima_os_maintenance::update_window::now()?,
        )
    });
    if let Err(error) = started {
        eprintln!("anima-os-update: the restart drain record was not updated: {error}");
    }
}

/// Try `check` up to `attempts` times, `interval` apart; the last error decides.
pub(super) async fn retry<C, Checked, S, Slept>(
    attempts: u32,
    interval: Duration,
    mut check: C,
    mut sleep: S,
) -> Result<()>
where
    C: FnMut() -> Checked,
    Checked: Future<Output = Result<()>>,
    S: FnMut(Duration) -> Slept,
    Slept: Future<Output = ()>,
{
    let mut last = Error::Refused("The new system was not checked.");
    for attempt in 1..=attempts {
        if attempt > 1 {
            sleep(interval).await;
        }
        match check().await {
            Ok(()) => return Ok(()),
            Err(error) => {
                eprintln!("anima-os-update: health check {attempt} of {attempts}: {error}");
                last = error;
            }
        }
    }
    Err(last)
}

async fn local_checks() -> Result<()> {
    let options = command::run("findmnt", &["-n", "-o", "OPTIONS", "/"]).await?;
    if !options.trim().split(',').any(|option| option == "ro") {
        return Err(Error::Refused("The system root is not protected."));
    }
    for unit in units(Path::new(ENROLLMENT).exists()) {
        let state = command::run(
            "systemctl",
            &["show", "--property=ActiveState", "--value", unit],
        )
        .await?;
        if !proves_health(unit, &state) {
            return Err(Error::Refused(
                "A required system service is not running on the new system.",
            ));
        }
    }
    let boot = anima_os_maintenance::recovery::boot_id()?.to_string();
    let record = std::fs::read_to_string(SCREEN).unwrap_or_default();
    if !proves_desktop(&record, &boot, |pid| {
        Path::new("/proc").join(pid.to_string()).exists()
    }) {
        return Err(Error::Refused(
            "The desktop did not start on the new system.",
        ));
    }
    if Path::new(HOSTING).exists() {
        let host = format!("unix://{}", anima_os_maintenance::hosting::SYSTEM_SOCKET);
        let arguments = ["--host", host.as_str(), "info", "--format", "{{.ID}}"];
        command::run_within(DOCKER, &arguments, Duration::from_secs(20))
            .await
            .map_err(|_| {
                Error::Refused("The container engine does not answer on the new system.")
            })?;
    }
    Ok(())
}
