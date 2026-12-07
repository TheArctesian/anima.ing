//! The menu bar or tray item (AWK-004).

use tauri::{
    AppHandle, Manager,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
};

use super::{control::Status, level::Level, lid_set_up::Lid};
use crate::web_view::MAIN;

const OFF: &str = "stay-awake-off";
const AWAKE: &str = "stay-awake-awake";
const LID_CLOSED: &str = "stay-awake-lid-closed";
const OPEN: &str = "open";
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const STOP_RDP: &str = "stop-rdp";

pub struct Lines {
    off: CheckMenuItem<tauri::Wry>,
    awake: CheckMenuItem<tauri::Wry>,
    lid_closed: CheckMenuItem<tauri::Wry>,
}

#[must_use]
pub fn level_of(id: &str) -> Option<Level> {
    match id {
        OFF => Some(Level::Off),
        AWAKE => Some(Level::Awake),
        LID_CLOSED => Some(Level::LidClosed),
        _ => None,
    }
}

#[must_use]
pub fn lid_text(lid: Lid) -> &'static str {
    match lid {
        Lid::Ready => "Keep awake with the lid closed",
        #[cfg(unix)]
        Lid::NeedsSetUp => "Keep awake with the lid closed (set up in Settings)",
        Lid::Unsupported => "Keep awake with the lid closed (not available on this desktop)",
    }
}

/// # Errors
/// Tauri's error when the menu or the tray item could not be made.
pub fn build(app: &AppHandle, status: Status) -> tauri::Result<()> {
    let none: Option<&str> = None;
    let lines = Lines {
        off: CheckMenuItem::with_id(app, OFF, "Stay awake: off", true, false, none)?,
        awake: CheckMenuItem::with_id(app, AWAKE, "Keep awake", true, false, none)?,
        lid_closed: CheckMenuItem::with_id(
            app,
            LID_CLOSED,
            lid_text(status.lid),
            true,
            false,
            none,
        )?,
    };
    let open = MenuItem::with_id(app, OPEN, "Open Anima.ing", true, none)?;
    let menu = Menu::with_items(
        app,
        &[
            &lines.off,
            &lines.awake,
            &lines.lid_closed,
            &PredefinedMenuItem::separator(app)?,
            &open,
        ],
    )?;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    let stop_rdp = {
        let line = MenuItem::with_id(app, STOP_RDP, "Stop Remote Desktop", false, none)?;
        menu.append(&line)?;
        line
    };
    let mut tray = TrayIconBuilder::with_id("anima")
        .menu(&menu)
        .tooltip("Anima.ing")
        .on_menu_event(|app, event| on_menu_event(app, &event));
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    let tray = tray.build(app)?;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    remote::watch(tray, stop_rdp);
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    drop(tray);
    app.manage(lines);
    show(app, status);
    Ok(())
}

pub fn show(app: &AppHandle, status: Status) {
    let Some(lines) = app.try_state::<Lines>() else {
        return;
    };
    // A line that could not be redrawn keeps its old mark until the next change.
    let _ = lines.off.set_checked(status.level == Level::Off);
    let _ = lines.awake.set_checked(status.level == Level::Awake);
    let _ = lines
        .lid_closed
        .set_checked(status.level == Level::LidClosed);
    let _ = lines.lid_closed.set_enabled(status.lid == Lid::Ready);
    let _ = lines.lid_closed.set_text(lid_text(status.lid));
}

fn on_menu_event(app: &AppHandle, event: &MenuEvent) {
    let id = event.id().as_ref();
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    if id == STOP_RDP {
        let app = app.clone();
        std::mem::drop(tauri::async_runtime::spawn_blocking(move || {
            if crate::link::rdp::stop(&app.state::<crate::link::Changing>()).is_err() {
                use tauri_plugin_dialog::DialogExt as _;
                app.dialog().message("Anima could not finish turning off Remote Desktop. Try again from Settings.").show(|_| {});
            }
        }));
        return;
    }
    if let Some(level) = level_of(id) {
        super::choose_from_tray(app, level);
    } else if id == OPEN
        && let Some(window) = app.get_window(MAIN)
    {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// The local mark of the bundled RDP host (MRDP-005): the stop line works only while the host
/// runs, and the menu bar says when a remote client sees this desktop.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod remote {
    use std::{thread, time::Duration};
    use tauri::{menu::MenuItem, tray::TrayIcon};

    const LOOK: Duration = Duration::from_secs(1);

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Remote {
        Off,
        Waiting,
        Active,
    }

    fn now() -> Remote {
        if crate::link::rdp::in_session() {
            Remote::Active
        } else if crate::link::rdp::running() {
            Remote::Waiting
        } else {
            Remote::Off
        }
    }

    pub fn watch(tray: TrayIcon, stop: MenuItem<tauri::Wry>) {
        thread::spawn(move || {
            let mut shown = None;
            loop {
                let remote = now();
                if shown != Some(remote) {
                    show(&tray, &stop, remote);
                    shown = Some(remote);
                }
                thread::sleep(LOOK);
            }
        });
    }

    /// A mark that could not be redrawn keeps its old state until the next change.
    fn show(tray: &TrayIcon, stop: &MenuItem<tauri::Wry>, remote: Remote) {
        let _ = stop.set_enabled(remote != Remote::Off);
        let (tooltip, title) = match remote {
            Remote::Off => ("Anima.ing", None),
            Remote::Waiting => ("Anima.ing: Remote Desktop is on", None),
            Remote::Active => (
                "Anima.ing: a remote session sees this desktop",
                Some("Remote session"),
            ),
        };
        let _ = tray.set_tooltip(Some(tooltip));
        let _ = tray.set_title(title);
    }
}
