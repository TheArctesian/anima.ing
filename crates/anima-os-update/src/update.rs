mod floor;
mod health;
pub mod withdrawal;

use crate::{Error, Result, boot, download, feed, state};
use anima_os_maintenance::Admission;
use floor::Known;
use serde_json::{Value, json};
use std::path::Path;

pub async fn check() -> Result<Value> {
    let listing = feed::listing().await?;
    let previous = state::read()?;
    let current = boot::current()?;
    let installed = boot::release_version(&current)?;
    let release = listing.choose(installed.as_deref());
    let mut known = Vec::new();
    if let Some(version) = installed.as_deref() {
        known.push(Known {
            version,
            system: Some(&current),
        });
    }
    if let Some(version) = previous["highest"].as_str() {
        let system = previous["system"]
            .as_str()
            .filter(|_| previous["version"].as_str() == Some(version));
        known.push(Known { version, system });
    }
    floor::admit(&release.version, &release.system, &known)?;
    let withdrawn = withdrawal::withdrawn(&listing, &previous).map(str::to_owned);
    Ok(json!({
        "available": release.system != current, "release": release, "current": current,
        "state": previous, "stagedWithdrawn": withdrawn,
    }))
}

async fn download() -> Result<Value> {
    download_checked(check().await?).await
}

pub async fn download_checked(checked: Value) -> Result<Value> {
    let previous = state::read()?;
    if matches!(previous["phase"].as_str(), Some("staged" | "booting")) {
        return Err(Error::Refused(
            "Finish or roll back the pending update before downloading another.",
        ));
    }
    no_drive_job()?;
    state::progress("checking", None, None)?;
    let result = stage(checked, &previous).await;
    if result.is_ok() {
        state::clear_progress()?;
    }
    result
}

/// The new drive gets the boot files of the systems that its job began with (OS3-R42).
fn no_drive_job() -> Result<()> {
    if anima_os_maintenance::drive_job_holds_systems() {
        return Err(Error::Refused(
            "A system drive is being added. Try again when that is done.",
        ));
    }
    Ok(())
}

/// Systems that must keep their kernels and generations while this node stages another.
fn retained<'a>(state: &'a Value, current: &'a str) -> Vec<&'a str> {
    let mut systems = vec![current];
    systems.extend(
        ["system", "previous"]
            .iter()
            .filter_map(|key| state[*key].as_str()),
    );
    systems
}

async fn stage(checked: Value, previous: &Value) -> Result<Value> {
    let release: feed::Release = serde_json::from_value(checked["release"].clone())?;
    if checked["available"] == false {
        download::discard_except(None)?;
        return Ok(json!({"phase":"current","version":release.version}));
    }
    let current = boot::current()?;
    boot::retention::prune(&retained(previous, &current))?;
    if !download::space(&release)? {
        boot::retention::collect().await?;
        if !download::space(&release)? {
            return Err(Error::Refused(
                "Not enough free space to stage the update while retaining recovery.",
            ));
        }
    }
    download::fetch(&release).await?;
    let imported = download::import(&release).await;
    download::remove(&download::archive(&release))?;
    imported?;
    state::progress("staging", None, None)?;
    let _admission = Admission::configuration()?;
    no_drive_job()?;
    let current = boot::stage(&release.system).await?;
    let value = json!({"phase":"staged","version":release.version,"highest":release.version,"system":release.system,"previous":current});
    state::save(&value)?;
    boot::retention::prune(&[&current, &release.system])?;
    Ok(value)
}

/// Remove what the last blessed update left behind, once, then let the store collect it.
pub async fn collect_retired() -> Result<Value> {
    let mut retained_state = state::read()?;
    if retained_state["collect"] != true || retained_state["phase"] != "current" {
        return Ok(Value::Null);
    }
    no_drive_job()?;
    let current = boot::current()?;
    let removed = boot::retention::prune(&retained(&retained_state, &current))?;
    boot::retention::collect().await?;
    if let Some(fields) = retained_state.as_object_mut() {
        fields.remove("collect");
    }
    state::save(&retained_state)?;
    Ok(json!({"removed":removed}))
}

async fn rollback(mut lease: anima_os_maintenance::Lease) -> Result<Value> {
    let mut pending = state::read()?;
    let previous = pending["previous"].as_str().ok_or(Error::Refused(
        "There is no previous update to roll back to.",
    ))?;
    if !Path::new(boot::ENTRIES)
        .join("anima-current.conf")
        .is_file()
    {
        return Err(Error::Refused(
            "There is no previous update to roll back to.",
        ));
    }
    boot::check_rollback(previous)?;
    boot::check_start_rule(previous).await?;
    lease.dispatching()?;
    boot::profile(previous).await?;
    boot::select("anima-current.conf").await?;
    pending["phase"] = json!("rolled-back");
    state::save(&pending)?;
    boot::reboot().await?;
    Ok(pending)
}

/// A candidate that failed its health check restarts at once, so the boot counter can fall
/// back. It waits for no idle node: running containers must not keep a bad system (OS3-R15).
async fn failure() -> Result<Value> {
    let pending = state::read()?;
    if pending["phase"] == "booting" && pending["system"] == boot::current()? {
        boot::check_boot_retry(system_of(&pending, "previous")?)?;
        boot::reboot().await?;
    }
    Ok(pending)
}

pub async fn dispatch(action: &str, lease: Option<anima_os_maintenance::Lease>) -> Result<Value> {
    match action {
        "check" => check().await,
        "automatic" => crate::automatic::run().await,
        "download" => download().await,
        "health" => health::run().await,
        "rollback" => {
            rollback(lease.ok_or(Error::Refused("Maintenance ownership is required."))?).await
        }
        "activate" => {
            let lease = lease.ok_or(Error::Refused("Maintenance ownership is required."))?;
            activate(activation_target()?, lease).await
        }
        "failure" => failure().await,
        _ => Err(Error::Refused("Unknown update operation.")),
    }
}

pub fn activation_target() -> Result<Value> {
    let pending = state::read()?;
    if pending["phase"] != "staged" {
        return Err(Error::Refused("Download and verify an update first."));
    }
    boot::check_activation(
        system_of(&pending, "system")?,
        system_of(&pending, "previous")?,
    )?;
    Ok(pending)
}

/// Each activation, by a person, a window or the unattended timer, reads the feed again first.
pub async fn activate(mut pending: Value, mut lease: anima_os_maintenance::Lease) -> Result<Value> {
    withdrawal::require_offered(&pending).await?;
    lease.dispatching()?;
    pending["phase"] = json!("booting");
    state::save(&pending)?;
    boot::activate().await?;
    Ok(pending)
}

pub(super) fn system_of<'a>(pending: &'a Value, key: &str) -> Result<&'a str> {
    pending[key]
        .as_str()
        .ok_or(Error::Refused("The retained update systems are invalid."))
}
