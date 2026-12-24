//! `anima-hub busy`: what a restart of this hub would stop, for the desktop app on the same computer
//! (UPD-003, R-896). Counts only; no name, address or content of a session or a build (LOG-007).

use anima_hub::{
    config::Config,
    fleet::{builds, sessions},
};

use crate::{StartError, connect};

/// Prints one JSON line, `{"liveSessions":…,"builds":…}`.
pub(super) async fn show(config: &Config) -> Result<(), StartError> {
    let pool = connect(config).await?;
    let live = sessions::live_total(&pool)
        .await
        .map_err(StartError::CountSessions)?;
    let running = builds::running_jobs(&pool)
        .await
        .map_err(StartError::CountBuilds)?;
    println!(
        "{}",
        serde_json::json!({ "liveSessions": live, "builds": running })
    );
    Ok(())
}
