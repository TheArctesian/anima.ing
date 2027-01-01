//! Copy the boot files of the proven system to the other drive of a mirrored system (OS3-R42), so
//! that the computer starts from either drive. A version on trial is never copied.
mod files;
mod partition;
pub mod record;
#[cfg(test)]
mod tests;

use crate::{Error, Result, command, state};
use files::{Plan, Start};
use partition::Other;
pub use partition::mirrored;
use serde_json::{Value, json};
use std::{fs, path::Path};

const TARGET: &str = "/run/anima-boot-copy";

/// `boot-copy`. It changes nothing on one drive. The record keeps a copy that failed or could not
/// be made, for the warning of the console. The caller may hold the maintenance lock.
pub async fn run() -> Result<Value> {
    state::prepare()?;
    let _lock = state::writer()?;
    let current = super::current()?;
    if !proven(&state::read()?, &current) {
        return Err(Error::NotProven);
    }
    match copy(&current).await {
        Ok(outcome) => {
            match outcome {
                "one-drive" => record::clear()?,
                "drive-missing" => record::save("stale", record::copied().as_deref())?,
                _ => record::save("current", Some(&current))?,
            }
            Ok(json!({"bootCopy": outcome, "system": current}))
        }
        Err(error) => {
            record::save("stale", record::copied().as_deref())?;
            Err(error)
        }
    }
}

/// The system that runs now worked: it is no trial, and the update record knows it.
fn proven(state: &Value, current: &str) -> bool {
    match state["phase"].as_str() {
        Some("idle") => true,
        Some("current") => state["system"] == current,
        Some("staged" | "rolled-back" | "withdrawn") => state["previous"] == current,
        _ => false,
    }
}

async fn copy(current: &str) -> Result<&'static str> {
    let device = match partition::other().await? {
        Other::None => return Ok("one-drive"),
        Other::Missing => return Ok("drive-missing"),
        Other::Disk(disk) => partition::boot_partition(&disk).await?,
    };
    super::check_current(current)?;
    let hash = super::retention::asset_name(current)
        .ok_or(Error::Refused("The boot system identity is invalid."))?;
    let start = Start {
        system: Path::new(current),
        hash,
        entry: super::entry_text(current, hash, "Anima OS", 1)?,
        menu: super::loader(files::ENTRY),
    };
    let plan = Plan::new(Path::new("/boot"), start)?;
    fs::create_dir_all(TARGET)?;
    command::run(
        "mount",
        &[
            "-t",
            "vfat",
            "-o",
            "umask=0077,nodev,nosuid,noexec",
            &device,
            TARGET,
        ],
    )
    .await?;
    let written = plan.write(Path::new(TARGET));
    let synced = command::run("sync", &["--file-system", TARGET]).await;
    let released = command::run("umount", &[TARGET]).await;
    let changed = written?;
    synced?;
    released?;
    Ok(if changed { "copied" } else { "unchanged" })
}
