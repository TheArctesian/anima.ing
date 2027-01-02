use crate::{Result, feed, quarantine, state, update};
use anima_os_maintenance::Admission;
use serde_json::{Value, json};

/// Timer runs never activate a system, retry the release that last rolled back or keep a staged
/// release that its feed withdrew.
/// After a blessed update they first remove what it retired (OS3-R15).
pub async fn run() -> Result<Value> {
    let retained = state::read()?;
    if retained["phase"] == "booting" {
        return Ok(retained);
    }
    if anima_os_maintenance::drive_job_holds_systems() {
        return Ok(json!({"phase":"held","reason":"drive-job"}));
    }
    if retained["phase"] == "staged" {
        // A staged release stays until its feed withdraws it (AOS-027); then a newer one follows.
        match update::check().await {
            Ok(checked) if !checked["stagedWithdrawn"].is_null() => {
                let _admission = Admission::configuration()?;
                update::withdrawal::withdraw(retained).await?;
            }
            _ => return Ok(retained),
        }
    }
    update::collect_retired().await?;
    let retained = state::read()?;
    let checked = update::check().await?;
    let release: feed::Release = serde_json::from_value(checked["release"].clone())?;
    if checked["available"] == false {
        return Ok(json!({"phase":"current","version":release.version}));
    }
    let fell_back = retained["phase"] == "rolled-back" && retained["version"] == release.version;
    if fell_back || quarantine::holds(&release.version)? {
        return Ok(json!({"phase":"held","reason":"previous-rollback","version":release.version}));
    }
    update::download_checked(checked).await
}
