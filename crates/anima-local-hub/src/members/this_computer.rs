//! The daemon of this computer, which runs the hub's agent work on the one-click hub (R-782,
//! task TH220). The hub is told the daemon's folder and reads its enrolment there; the daemon is
//! told the hub's folders, which it walls off from each run.

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use anima_database::owner_only;

use crate::Folders;

/// What the hub reads: the folder of the daemon of this computer.
pub(super) const THIS_COMPUTER_DAEMON: &str = "ANIMA_THIS_COMPUTER_DAEMON";

/// The folder of the daemon of the same person, as `anima-daemon` finds it
/// (`crates/daemon/src/config/home.rs`): `ANIMA_DAEMON_HOME`, else the folder of the system.
/// `None` on Windows, or when no absolute folder follows from the environment.
#[must_use]
pub fn this_computer_daemon(env: impl Fn(&str) -> Option<String>, macos: bool) -> Option<PathBuf> {
    if cfg!(windows) {
        return None;
    }
    let given = |name: &str| env(name).filter(|value| Path::new(value).is_absolute());
    let folder = if let Some(set) = given("ANIMA_DAEMON_HOME") {
        PathBuf::from(set)
    } else if macos {
        Path::new(&given("HOME")?).join("Library/Application Support/anima-daemon")
    } else if let Some(config) = given("XDG_CONFIG_HOME") {
        Path::new(&config).join("anima-daemon")
    } else {
        Path::new(&given("HOME")?).join(".config/anima-daemon")
    };
    Some(folder)
}

/// The file in the daemon's folder that names the hub's folders. The daemon reads it at each
/// start of an agent program (`crates/daemon/src/threads/program/hub_root.rs`), never the
/// environment of a run (K12 Section 14, `contracts/conventions.md`).
pub const HUB_FOLDERS: &str = "one-click-hub.json";

/// Pure: what [`HUB_FOLDERS`] holds, the hub root and the folder of the database's socket.
/// `None` when a path is not UTF-8, which the daemon could not read back.
fn hub_folders(folders: &Folders) -> Option<String> {
    let root = folders.root().to_str()?;
    let socket_folder = folders.database().socket_folder().to_str()?;
    Some(serde_json::json!({ "root": root, "socketFolder": socket_folder }).to_string())
}

/// Writes [`HUB_FOLDERS`] in `daemon`, whole or not at all, owner only. Makes the folder (0700)
/// when the daemon is not installed yet, so a daemon installed later walls the hub off too.
///
/// # Errors
/// When a path is not UTF-8, or the folder or the file cannot be written.
pub fn tell_the_daemon(daemon: &Path, folders: &Folders) -> io::Result<()> {
    let text = hub_folders(folders)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "a folder is not UTF-8"))?;
    let mut make = std::fs::DirBuilder::new();
    make.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
    make.create(daemon)?;
    let file = daemon.join(HUB_FOLDERS);
    let being_written = daemon.join(format!("{HUB_FOLDERS}.new"));
    let mut new = owner_only::new_file(&being_written)?;
    new.write_all(text.as_bytes())?;
    new.sync_all()?;
    std::fs::rename(&being_written, file)
}

#[cfg(all(test, unix))]
mod tests {
    use std::path::PathBuf;

    use super::{HUB_FOLDERS, tell_the_daemon, this_computer_daemon};
    use crate::Folders;
    use std::os::unix::fs::PermissionsExt as _;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    #[test]
    fn r782_the_hub_is_told_the_folder_where_the_daemon_of_the_person_keeps_its_enrolment() {
        let home = env(&[("HOME", "/Users/person")]);
        assert_eq!(
            this_computer_daemon(&home, true),
            Some(PathBuf::from(
                "/Users/person/Library/Application Support/anima-daemon"
            ))
        );
        assert_eq!(
            this_computer_daemon(&home, false),
            Some(PathBuf::from("/Users/person/.config/anima-daemon"))
        );
        let xdg = env(&[
            ("HOME", "/home/person"),
            ("XDG_CONFIG_HOME", "/home/person/cfg"),
        ]);
        assert_eq!(
            this_computer_daemon(&xdg, false),
            Some(PathBuf::from("/home/person/cfg/anima-daemon"))
        );
        let set = env(&[
            ("HOME", "/home/person"),
            ("ANIMA_DAEMON_HOME", "/srv/daemon"),
        ]);
        assert_eq!(
            this_computer_daemon(&set, true),
            Some(PathBuf::from("/srv/daemon"))
        );
        let relative = env(&[("HOME", "home"), ("XDG_CONFIG_HOME", "")]);
        assert_eq!(this_computer_daemon(&relative, false), None);
        assert_eq!(this_computer_daemon(env(&[]), false), None);
    }

    #[test]
    fn r782_the_daemon_is_told_the_folders_of_the_hub_that_it_walls_off() {
        let place = tempfile::tempdir().unwrap();
        let daemon = place.path().join("config/anima-daemon");
        let folders = Folders::new(
            PathBuf::from("/data/custom hub"),
            PathBuf::from("/run/user/1000/anima"),
        )
        .unwrap();
        tell_the_daemon(&daemon, &folders).unwrap();
        let written: serde_json::Value =
            serde_json::from_slice(&std::fs::read(daemon.join(HUB_FOLDERS)).unwrap()).unwrap();
        assert_eq!(
            written,
            serde_json::json!({"root": "/data/custom hub", "socketFolder": "/run/user/1000/anima"})
        );
        let mode =
            |path: &std::path::Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&daemon), 0o700);
        assert_eq!(mode(&daemon.join(HUB_FOLDERS)), 0o600);
    }

    #[test]
    fn r782_a_link_in_the_place_of_the_file_is_replaced_not_followed() {
        let place = tempfile::tempdir().unwrap();
        let elsewhere = place.path().join("elsewhere");
        std::fs::write(&elsewhere, "kept").unwrap();
        let daemon = place.path().join("daemon");
        std::fs::create_dir(&daemon).unwrap();
        std::os::unix::fs::symlink(&elsewhere, daemon.join(HUB_FOLDERS)).unwrap();
        std::os::unix::fs::symlink(&elsewhere, daemon.join(format!("{HUB_FOLDERS}.new"))).unwrap();
        let folders = Folders::new(PathBuf::from("/hub"), PathBuf::from("/sockets")).unwrap();
        tell_the_daemon(&daemon, &folders).unwrap();
        assert_eq!(std::fs::read_to_string(&elsewhere).unwrap(), "kept");
        assert!(
            std::fs::symlink_metadata(daemon.join(HUB_FOLDERS))
                .unwrap()
                .is_file()
        );
    }
}
