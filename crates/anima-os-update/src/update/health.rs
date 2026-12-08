//! Decide from local facts whether the booted candidate is good, then keep it (OS3-R15).
#[cfg(test)]
mod tests;

use crate::{Error, Result, boot, command, state};
use anima_os_maintenance::Admission;
use serde_json::{Value, json};
use std::path::Path;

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

pub async fn run() -> Result<Value> {
    let mut pending = state::read()?;
    let current = boot::current()?;
    if pending["phase"] == "current" && pending["system"] == current.as_str() {
        // A power loss after the durable steps leaves the counted entry unblessed.
        boot::bless().await?;
        return Ok(pending);
    }
    if pending["phase"] != "booting" {
        return Ok(pending);
    }
    let _admission = Admission::configuration()?;
    if pending["system"] != current {
        boot::check_rollback(&current)?;
        boot::profile(&current).await?;
        pending["phase"] = json!("rolled-back");
        state::save(&pending)?;
        boot::select("anima-current.conf").await?;
        return Ok(pending);
    }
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
    boot::check_current(&current)?;
    boot::profile(&current).await?;
    boot::pin("current", &current)?;
    pending["phase"] = json!("current");
    pending["collect"] = json!(true);
    state::save(&pending)?;
    // Bless last: until here a failure leaves the counter running, so the boot can fall back.
    boot::bless().await?;
    Ok(pending)
}
