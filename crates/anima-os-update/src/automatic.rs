use crate::{Result, feed, quarantine, state, update};
use serde_json::{Value, json};

/// Timer runs never activate a system or retry the release that last rolled back.
/// After a blessed update they first remove what it retired (OS3-R15).
pub async fn run() -> Result<Value> {
    let retained = state::read()?;
    if matches!(retained["phase"].as_str(), Some("staged" | "booting")) {
        return Ok(retained);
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
