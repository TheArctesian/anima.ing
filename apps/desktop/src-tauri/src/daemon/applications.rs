//! Puts the two programs of Manage applications beside the daemon's copy, where
//! `anima-daemon applications on` takes them from (H33, HOST-028). Linux only: the macOS engine
//! waits for OD-HOST-25. A failure leaves the daemon as it is and logs a fixed line (LOG-007).

use std::{fs, path::Path};

use tauri_plugin_log::log;

use super::{placement, trust::User};

/// The bundle names them `binaries/<name>`; Tauri puts them beside the app.
pub const PROGRAMS: [&str; 2] = ["anima-applications", "anima-hosting-settings"];

/// Copies each program carried beside `carried_daemon` to the folder of `copy` when its bytes
/// differ; a program that the bundle does not carry is left out.
pub fn place_beside(carried_daemon: &Path, copy: &Path, user: User) {
    let (Some(from), Some(to)) = (carried_daemon.parent(), copy.parent()) else {
        return;
    };
    for name in PROGRAMS {
        let (carried, placed) = (from.join(name), to.join(name));
        if !carried.is_file() || same(&carried, &placed) {
            continue;
        }
        if let Err(error) = placement::place(&carried, &placed, user) {
            log::warn!("{name} was not put beside the daemon: {error}");
        }
    }
}

fn same(one: &Path, other: &Path) -> bool {
    matches!((fs::read(one), fs::read(other)), (Ok(one), Ok(other)) if one == other)
}
