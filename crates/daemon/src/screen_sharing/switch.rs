//! The screen-sharing switch of the person at this computer (LVS-W4, LVS-014):
//! `anima-daemon screen-sharing <on | off | state>`. It runs the private `WayVNC` host of LVS-W2 in
//! a systemd user unit, so that the host does not depend on the desktop app. Only a person at the
//! computer runs it: the hub and the MCP tools cannot (CLI plan Section 7). Nothing here reads,
//! writes or prints a credential (LVS-015).

mod places;
mod steps;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use crate::config::home::Home;
pub use places::{Link, Places, UNIT};

/// What `anima-daemon screen-sharing` does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Turn {
    /// `on [--bundle <folder>]`: the folder holds `bin/wayvnc` of the app package.
    On {
        bundle: Option<PathBuf>,
    },
    Off,
    State,
}

impl Turn {
    /// `on [--bundle <folder>]`, `off` or `state`; `None` for any other words.
    pub fn parse(mut args: impl Iterator<Item = String>) -> Option<Self> {
        let turn = match (args.next().as_deref(), args.next().as_deref(), args.next()) {
            (Some("on"), None, None) => Self::On { bundle: None },
            (Some("on"), Some("--bundle"), Some(folder)) if folder.starts_with('/') => Self::On {
                bundle: Some(folder.into()),
            },
            (Some("off"), None, None) => Self::Off,
            (Some("state"), None, None) => Self::State,
            _ => return None,
        };
        args.next().is_none().then_some(turn)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SwitchError {
    #[error("no home folder: set HOME")]
    NoHome,
    #[error(
        "no private WayVNC bundle: run this from the Anima app package, or give --bundle <folder>, the folder that holds bin/wayvnc"
    )]
    NoBundle,
    #[error(
        "this anima-daemon runs from inside the app package; run the installed anima-daemon, so that screen sharing outlives the app"
    )]
    Packaged,
    #[error("the folder of this program is unknown: {0}")]
    Program(std::io::ErrorKind),
    #[error("the WayVNC bundle could not be copied to {0}: {1}")]
    Copy(PathBuf, std::io::ErrorKind),
    #[error("the unit file {0} could not be changed: {1}")]
    Unit(PathBuf, std::io::ErrorKind),
    #[error("`systemctl --user {0}` failed; `journalctl --user -u anima-screen-sharing` tells why")]
    Systemctl(&'static str),
    #[error("this computer has no link to a hub: anima-link is not installed")]
    NoLink,
    #[error("the link did not change its open ports")]
    Ports,
}

/// # Errors
/// [`SwitchError`] at the first step that fails; the steps before it stay done.
pub async fn turn(
    turn: Turn,
    env: impl Fn(&str) -> Option<String>,
) -> Result<&'static str, SwitchError> {
    let places = Places::of_this_user(&env).ok_or(SwitchError::NoHome)?;
    match turn {
        Turn::On { bundle } => on(&places, bundle, env("APPDIR")).await,
        Turn::Off => off(&places).await,
        Turn::State => state(&places).await,
    }
}

async fn on(
    places: &Places,
    bundle: Option<PathBuf>,
    appdir: Option<String>,
) -> Result<&'static str, SwitchError> {
    let daemon = std::env::current_exe().map_err(|error| SwitchError::Program(error.kind()))?;
    if places::packaged(&daemon, appdir.as_deref()) {
        return Err(SwitchError::Packaged);
    }
    let link = places.link().ok_or(SwitchError::NoLink)?;
    let source = places
        .bundle_source(bundle.as_deref(), appdir.as_deref(), &daemon)
        .ok_or(SwitchError::NoBundle)?;
    if source != places.bundle() {
        steps::copy_bundle(&source, &places.bundle())?;
    }
    // The app's saved choice would close the port again at its next start (LVS-014).
    steps::forget_app_choice(&link);
    steps::write_unit(&places.unit_file(), &places::unit_text(&daemon))?;
    steps::systemctl(&["daemon-reload"]).await?;
    steps::systemctl(&["enable", UNIT]).await?;
    // `Type=notify`: this returns when the host is ready, or fails when it cannot start.
    steps::systemctl(&["restart", UNIT]).await?;
    steps::ports(&link, Some(true)).await?;
    Ok(
        "Screen sharing is on: the host runs as the user unit anima-screen-sharing.service and port 5900 of the link is open.",
    )
}

async fn off(places: &Places) -> Result<&'static str, SwitchError> {
    if let Some(link) = places.link() {
        steps::ports(&link, Some(false)).await?;
        steps::forget_app_choice(&link);
    }
    let unit = places.unit_file();
    if unit.is_file() {
        steps::systemctl(&["disable", "--now", UNIT]).await?;
        std::fs::remove_file(&unit).map_err(|error| SwitchError::Unit(unit, error.kind()))?;
        steps::systemctl(&["daemon-reload"]).await?;
    }
    Ok("Screen sharing is off: port 5900 of the link is closed and the host is stopped.")
}

async fn state(places: &Places) -> Result<&'static str, SwitchError> {
    let running = steps::active().await;
    let open = match places.link() {
        Some(link) => steps::ports(&link, None).await?.contains(&5900),
        None => false,
    };
    Ok(places::state_line(running, open))
}

/// The bundle and the link socket of the unit's host, from this process's environment.
#[must_use]
pub fn unit_paths() -> Option<(PathBuf, PathBuf)> {
    let env = |name: &str| std::env::var(name).ok();
    let places = Places::of_this_user(env)?;
    let home = Home::locate(env, false).ok()?;
    Some((places.wayvnc(), home.link_socket()))
}

/// Tells systemd that the unit's host is ready (`Type=notify`).
///
/// # Errors
/// When `NOTIFY_SOCKET` is missing or the message cannot be sent.
pub fn notify_ready() -> std::io::Result<()> {
    steps::notify(b"READY=1")
}
