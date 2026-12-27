//! This device's link to a hub (one-click plan S6, 2.6, HMD-058). No rule of the link is here (REPO-003).
//! Only the main web view may ask (WEB-007). The invite reaches `anima-link` on standard input only and is never logged (LOG-007).

pub mod access;
#[cfg(unix)]
mod copy;
#[cfg(windows)]
#[path = "link/copy/windows.rs"]
mod copy;
mod device;
mod error;
pub mod exit;
mod exit_peers;
mod folder;
mod joining;
mod kept;
pub mod open_ports;
mod printed;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[path = "link/rdp/host.rs"]
pub mod rdp;
mod repair;
mod restarts;
#[path = "link/session/viewer.rs"]
pub mod session;
mod shared;
mod state;
#[cfg(target_os = "linux")]
pub mod wayvnc;

#[cfg(all(test, unix))]
mod tests;

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use serde::Serialize;
use tauri::{Runtime, State, Webview};
use tauri_plugin_log::log;

pub use device::DeviceLink;
use device::Launch;
pub use error::LinkError;
pub use exit_peers::{ExitPeers, exit_peers};
use folder::LinkFolders;
use joining::Joined;
pub use joining::offer_address;
#[cfg(target_os = "macos")]
pub use kept::daemon_folder;
pub use kept::hosted_hub_opened;
#[cfg(windows)]
pub use kept::owns_background;
pub use kept::{daemon_home, daemon_socket, daemon_socket_of, serves_daemon};
pub use shared::identity as identity_channel;
pub use shared::{owner as controls_link, shutdown};
#[cfg(unix)]
pub use state::DeviceState;
pub use state::Event;
use state::{Phase, Reason};

const PROGRAM: &str = "anima-link";
const RESTART_AFTER: Duration = Duration::from_secs(10);
const CTL_LIMIT: Duration = Duration::from_secs(3);

pub use shared::Changing;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkStatus {
    pub joined: bool,
    pub state: Phase,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<f64>,
}

fn from_main(label: &str) -> Result<(), LinkError> {
    crate::web_view::caller(label).map_err(|_| LinkError::Caller)
}

fn folders() -> Result<LinkFolders, LinkError> {
    crate::user_folders::of_this_user()
        .map(|application| LinkFolders::below(&application))
        .ok_or(LinkError::NoHome)
}

/// `anima-link` sees only these variables of the app's environment.
fn environment(read: impl Fn(&str) -> Option<OsString>) -> Vec<(&'static str, OsString)> {
    #[cfg(unix)]
    let names = ["HOME", "TMPDIR"];
    #[cfg(windows)]
    let names = ["USERPROFILE", "LOCALAPPDATA", "SystemRoot", "TEMP", "TMP"];
    names
        .into_iter()
        .filter_map(|name| Some((name, read(name).filter(|value| !value.is_empty())?)))
        .collect()
}

fn launch(program: PathBuf, folder: &Path, port: u16) -> Launch {
    Launch {
        program,
        folder: folder.to_path_buf(),
        port,
        env: environment(|name| std::env::var_os(name)),
        #[cfg(unix)]
        daemon_socket: crate::user_folders::home()
            .and_then(|home| kept::socket_of_user(&home, shared::identity().ok()?)),
        #[cfg(windows)]
        daemon_socket: None,
        restart_after: RESTART_AFTER,
    }
}

pub fn start<R: Runtime>(app: &tauri::AppHandle<R>) {
    use tauri::Manager as _;
    let handle = app.clone();
    let restore = move || {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        rdp::restore(&handle.state::<Changing>());
        #[cfg(target_os = "linux")]
        wayvnc::restore(&handle);
        let _ = &handle;
    };
    if let Err(error) = shared::start(&app.state::<Arc<DeviceLink>>(), restore) {
        log::warn!("cannot coordinate the device link: {}", error.kind());
    }
}

fn resume(device: &DeviceLink, program: Option<PathBuf>, folders: &LinkFolders) {
    if !folders.device.is_dir() {
        return;
    }
    let Some(port) = folder::read_port(&folders.device) else {
        device.record(Event::Unable(Reason::NoPort));
        return;
    };
    if let Some(link) = kept::now(&folders.device, port) {
        // The unit may run an earlier app's copy; it gets this app's program (HMD-055).
        let application = crate::user_folders::of_this_user();
        let link = match (&program, application) {
            (Some(carried), Some(application)) => link.refresh(carried, &application),
            _ => link,
        };
        link.watch(device);
        return;
    }
    match program {
        Some(program) => device.start(launch(program, &folders.device, port)),
        None => device.record(Event::Unable(Reason::NotCarried)),
    }
}

/// A failure to remove the folder before is only logged: the join itself succeeded.
fn replace(
    device: &DeviceLink,
    program: PathBuf,
    folders: &LinkFolders,
    port: u16,
) -> Result<(), LinkError> {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    rdp::close();
    #[cfg(target_os = "linux")]
    wayvnc::close();
    device.stop();
    // A unit of the join before must not run while its folder is swapped.
    if let Some(before) = kept::now(&folders.device, port) {
        before.remove_because("this device joins a hub again")?;
    }
    if folders.take_next().is_err() {
        resume(device, Some(program), folders);
        let _ = folders.prepare_next();
        return Err(LinkError::Folder);
    }
    if folders.remove_old().is_err() {
        log::warn!("the device link's folder before the join was not removed");
    }
    device.start(launch(program, &folders.device, port));
    Ok(())
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, LinkError> + Send + 'static,
) -> Result<T, LinkError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or(Err(LinkError::Failed))
}

/// Joins this device to the hub of `invite`; returns the device key's fingerprint and local port.
/// On a hosted hub a unit of the user keeps the link running, or else the app runs it (HMD-058).
#[tauri::command]
pub async fn link_join<R: Runtime>(
    webview: Webview<R>,
    changing: State<'_, Changing>,
    device: State<'_, Arc<DeviceLink>>,
    invite: String,
) -> Result<Joined, LinkError> {
    from_main(webview.label())?;
    let invite = zeroize::Zeroizing::new(invite);
    let line = printed::invite(&invite)?;
    drop(invite);
    let claim = changing.claim()?;
    if !shared::owner() {
        return Err(LinkError::Busy);
    }
    let device = Arc::clone(&device);
    let result = blocking(move || {
        let _claim = claim;
        let program = shared::program().ok_or(LinkError::NotCarried)?;
        let folders = folders()?;
        let env = environment(|name| std::env::var_os(name));
        let joined = joining::join(&program, &folders, &line, &env)?;
        replace(&device, program.clone(), &folders, joined.port)?;
        if device.in_background() {
            let _ = folder::want_unit(&folders.device);
            kept::keep_or_run(&device, program, &folders.device, joined.port);
        }
        Ok(joined)
    })
    .await;
    match &result {
        Ok(_) => log::info!("this device joined a hub"),
        Err(error) => log::warn!("this device did not join a hub: {}", error.code()),
    }
    result
}

/// The link's state; its path and latency while it is up.
#[tauri::command]
pub async fn link_status<R: Runtime>(
    webview: Webview<R>,
    device: State<'_, Arc<DeviceLink>>,
) -> Result<LinkStatus, LinkError> {
    from_main(webview.label())?;
    let folders = folders()?;
    let now = device.state();
    let mut status = LinkStatus {
        joined: folders.device.is_dir(),
        state: now.phase,
        port: now.port,
        public_key: None,
        reason: now.reason,
        path: None,
        latency_ms: None,
    };
    if now.phase == Phase::Up
        && let Some((path, latency, key)) = blocking(move || Ok(link_path(&folders.device))).await?
    {
        status.path = Some(path);
        status.latency_ms = Some(latency);
        status.public_key = key;
    }
    Ok(status)
}

fn link_path(folder: &Path) -> Option<(String, f64, Option<String>)> {
    let program = crate::carried::program(PROGRAM)?;
    let env = environment(|name| std::env::var_os(name));
    let args = [
        OsString::from("ctl"),
        OsString::from("-state"),
        folder.as_os_str().to_owned(),
        OsString::from("status"),
    ];
    let invocation = crate::carried::run::Invocation {
        program: &program,
        args: &args.each_ref(),
        env: &env,
        limit: CTL_LIMIT,
    };
    let printed = crate::carried::run::run(&invocation).ok()?;
    printed::link_path(&printed)
}

/// Stops the device link and removes its folder with its key: this device leaves the hub.
#[tauri::command]
pub async fn link_leave<R: Runtime>(
    webview: Webview<R>,
    changing: State<'_, Changing>,
    device: State<'_, Arc<DeviceLink>>,
) -> Result<(), LinkError> {
    from_main(webview.label())?;
    let claim = changing.claim()?;
    if !shared::owner() {
        return Err(LinkError::Busy);
    }
    let device = Arc::clone(&device);
    let result = blocking(move || {
        let _claim = claim;
        let folders = folders()?;
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        rdp::close();
        #[cfg(target_os = "linux")]
        wayvnc::close();
        device.stop();
        if let Some(link) = kept::now(&folders.device, 0) {
            link.remove_because("this device leaves its hub")?;
            copy::unplace(&link.program);
            if let Some(application) = crate::user_folders::of_this_user() {
                copy::unplace(&copy::gateway::beside(&copy::destination(&application)));
            }
        }
        folders.remove().map_err(|_| LinkError::Folder)
    })
    .await;
    match &result {
        Ok(()) => log::info!("this device left its hub"),
        Err(error) => log::warn!("this device did not leave its hub: {}", error.code()),
    }
    result
}
