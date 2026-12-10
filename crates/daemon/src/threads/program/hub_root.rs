//! The folders of a one-click hub of the same person, closed to each agent program (R-782, task
//! TH220). `anima-local-hub` keeps its hub root (the vault key, the data keys, the files, the
//! database) and its sockets in folders of the person; the agent programs of the daemon run as
//! the same person in each mode of the sandbox, so the operating system walls them out: on Linux
//! `bwrap` puts an empty folder over each one and gives the program its own process numbers, on
//! macOS `sandbox-exec` denies each read, write and connection there. When no such folder exists
//! the program starts as it is. A missing wall program fails the start: never a start with no wall.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The wall of Linux: a mount namespace with an empty folder over each hub folder.
pub(super) const BWRAP: &str = "/usr/bin/bwrap";
/// The wall of macOS, as the jobs of the daemon use it.
pub(super) const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

/// The application folder of the desktop on macOS, as `anima-database` names it.
const MACOS_APPLICATION: &str = "Library/Application Support/ing.anima.desktop";
/// The socket of PostgreSQL in the socket folder of the hub.
const DATABASE_SOCKET: &str = ".s.PGSQL.5432";

/// The folders of the hub, and on macOS the sockets in them, that follow from the folders of the
/// person in `env` (`HOME`, `XDG_DATA_HOME`, `XDG_RUNTIME_DIR`), as `anima-database` places them.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct HubFolders {
    pub(super) folders: Vec<PathBuf>,
    pub(super) sockets: Vec<PathBuf>,
}

/// Pure: the places of a one-click hub for the person of `env`; none without an absolute `HOME`.
pub(super) fn hub_folders(env: &[(String, String)], macos: bool) -> HubFolders {
    let given = |name: &str| {
        env.iter()
            .find(|(key, value)| key == name && Path::new(value).is_absolute())
            .map(|(_, value)| PathBuf::from(value))
    };
    let Some(home) = given("HOME") else {
        return HubFolders::default();
    };
    if macos {
        let application = home.join(MACOS_APPLICATION);
        let (root, sockets) = (application.join("hub"), application.join("pg"));
        return HubFolders {
            sockets: vec![
                sockets.join(DATABASE_SOCKET),
                sockets.join("link.sock"),
                root.join("link/control.sock"),
            ],
            folders: vec![root, sockets],
        };
    }
    let share = given("XDG_DATA_HOME")
        .unwrap_or_else(|| home.join(".local/share"))
        .join("anima");
    let mut folders = vec![share.join("hub"), share.join("pg")];
    folders.extend(given("XDG_RUNTIME_DIR").map(|runtime| runtime.join("anima")));
    HubFolders {
        folders,
        sockets: Vec::new(),
    }
}

/// Pure: the program and arguments that start `program` behind the wall of `hub`, whose
/// folders all exist; `None` when `hub` holds no folder, so the program starts as it is.
pub(super) fn walled(
    (program, args): (&str, &[String]),
    hub: &HubFolders,
    macos: bool,
) -> Option<(OsString, Vec<OsString>)> {
    if hub.folders.is_empty() {
        return None;
    }
    let mut wall: Vec<OsString> = Vec::new();
    let wall_program = if macos {
        wall.push("-p".into());
        wall.push(profile(hub).into());
        for (at, path) in hub.folders.iter().chain(&hub.sockets).enumerate() {
            wall.push("-D".into());
            let mut parameter = OsString::from(format!("P{at}="));
            parameter.push(path);
            wall.push(parameter);
        }
        SANDBOX_EXEC
    } else {
        // A process number space of its own with its own /proc: /proc/<pid>/root of the hub
        // would otherwise lead past the empty folders.
        wall.extend(
            ["--dev-bind", "/", "/", "--unshare-pid", "--proc", "/proc"].map(OsString::from),
        );
        for folder in &hub.folders {
            wall.push("--tmpfs".into());
            wall.push(folder.into());
        }
        wall.push("--".into());
        BWRAP
    };
    wall.push(program.into());
    wall.extend(args.iter().map(OsString::from));
    Some((wall_program.into(), wall))
}

/// The profile of macOS: each path comes as a parameter (`-D`), so no path is written into it.
fn profile(hub: &HubFolders) -> String {
    use std::fmt::Write as _;
    let folders = hub.folders.len();
    let mut text = String::from("(version 1)\n(allow default)\n(deny file-read* file-write*");
    for at in 0..folders {
        let _ = write!(text, " (subpath (param \"P{at}\"))");
    }
    text.push_str(")\n");
    if !hub.sockets.is_empty() {
        text.push_str("(deny network-outbound");
        for at in folders..folders + hub.sockets.len() {
            let _ = write!(
                text,
                " (remote unix-socket (path-literal (param \"P{at}\")))"
            );
        }
        text.push_str(")\n");
    }
    text
}

/// I/O: the folders of `hub` that exist now, by their real path, with the sockets in them.
pub(super) fn existing(hub: HubFolders) -> HubFolders {
    let real = |path: &PathBuf| {
        let found = std::fs::symlink_metadata(path).ok()?;
        (found.is_dir() || found.file_type().is_symlink())
            .then(|| std::fs::canonicalize(path).ok())
            .flatten()
    };
    let folders: Vec<PathBuf> = hub.folders.iter().filter_map(real).collect();
    let sockets = hub
        .sockets
        .into_iter()
        .filter_map(|socket| {
            let parent = std::fs::canonicalize(socket.parent()?).ok()?;
            Some(parent.join(socket.file_name()?))
        })
        .collect();
    HubFolders { folders, sockets }
}

#[cfg(test)]
mod tests;
