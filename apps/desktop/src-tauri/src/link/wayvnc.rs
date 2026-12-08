//! The app owns a private daemon supervisor; closing its pipe ends sharing.
mod process;

use super::{Changing, LinkError, PROGRAM, access, folders, open_ports};
use std::{
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
use tauri::{AppHandle, Manager as _, Runtime};

static HOST: Mutex<Option<process::Host>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);
const ENABLED: &str = "wayvnc-on";

pub fn applicable() -> bool {
    std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
}

pub fn running() -> bool {
    HOST.lock()
        .is_ok_and(|mut host| host.as_mut().is_some_and(process::Host::running))
}

pub fn admit(program: &Path, folder: &Path) -> Result<open_ports::OpenPorts, LinkError> {
    let mut host = HOST.lock().map_err(|_| LinkError::Busy)?;
    if !host.as_mut().is_some_and(process::Host::running) {
        return Err(LinkError::DesktopSetup);
    }
    open_ports::ask_unchecked(program, folder, Some((5900, true)))
}

pub fn close() {
    if let Ok(mut host) = HOST.lock() {
        *host = None;
    }
}

pub fn off(folder: &Path) -> Result<(), LinkError> {
    close();
    let closed = crate::carried::program(PROGRAM)
        .ok_or(LinkError::NotCarried)
        .and_then(|program| open_ports::ask(&program, folder, Some((5900, false))));
    let forgotten = match std::fs::remove_file(folder.join(ENABLED)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(LinkError::Folder),
    };
    closed?;
    forgotten
}

pub async fn prepare<R: Runtime>(app: &AppHandle<R>, folder: &Path) -> Result<(), String> {
    let binary = app
        .path()
        .resource_dir()
        .map_err(|_| "The private WayVNC bundle is unavailable.")?
        .join("../../libexec/anima/wayvnc/bin/wayvnc");
    let folder = folder.to_path_buf();
    tauri::async_runtime::spawn_blocking(move || {
        let mut held = HOST.lock().map_err(|_| "Screen sharing is busy.")?;
        if held.as_mut().is_some_and(process::Host::running) {
            return Ok(());
        }
        *held = None;
        let program = crate::carried::program(PROGRAM).ok_or("The bundled link is unavailable.")?;
        open_ports::ask(&program, &folder, Some((5900, false)))
            .map_err(|_| "Could not close screen-sharing access before setup.")?;
        let port =
            super::folder::read_port(&folder).ok_or("Connect this computer to a hub first.")?;
        let socket = super::daemon_socket(port)
            .ok_or("Enroll this computer's daemon with this hub first.")?;
        let sequence = NEXT.fetch_add(1, Ordering::SeqCst);
        let host = process::Host::start(sequence, &binary, &socket, (&program, &folder))?;
        std::fs::write(folder.join(ENABLED), b"explicit local consent\n")
            .map_err(|_| "Could not save the screen-sharing choice.")?;
        *held = Some(host);
        Ok(())
    })
    .await
    .map_err(|_| "Screen-sharing setup stopped.".to_owned())?
    .map_err(str::to_owned)
}

pub fn restore<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let changing = app.state::<Changing>();
        let Ok(_claim) = changing.claim() else { return };
        let Ok(folder) = folders().map(|f| f.device) else {
            return;
        };
        if !folder.join(ENABLED).is_file()
            || !access::saved(&folder)
                .is_ok_and(|saved| saved.is_some_and(|ports| ports.contains(&5900)))
        {
            return;
        }
        let result = prepare(&app, &folder).await;
        if result.is_ok() {
            let opened = crate::carried::program(PROGRAM)
                .ok_or(LinkError::NotCarried)
                .and_then(|program| open_ports::ask(&program, &folder, Some((5900, true))));
            if opened.is_err() {
                close();
            }
        } else {
            // Only a fixed error from the supervisor, never captured process output.
            tauri_plugin_log::log::warn!(
                "Saved screen sharing could not restart; access remains closed. Open Settings to retry."
            );
        }
    });
}
