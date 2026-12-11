//! The wall between each agent program and a one-click hub of the same person (R-782, task
//! TH220). `anima-local-hub` writes the folders that it uses (its hub root and its socket
//! folder) into [`SETTING`] in the folder of this daemon; the holder reads them there at each
//! start, never from the environment of a run. While that setting exists, each program starts
//! behind a wall: on Linux `bwrap` puts an empty folder over the Anima folders and over the
//! runtime folder of the person, and gives the program its own process numbers and its own
//! IPC; on macOS `sandbox-exec` denies each read, write and socket connection there. A folder
//! of the setting that is missing, a setting that does not read, or no wall program refuses
//! the start: never a start with no wall. The wall runs as the same account: it keeps a run
//! from the files and the sockets of the hub, it is not a boundary against a determined program
//! of that account (K12 Section 14).

use std::ffi::OsString;
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use crate::threads::holder::{Shared, locked};

mod wall;
pub(in crate::threads) use wall::program_of;

/// The file in the folder of the daemon that names the folders of the one-click hub.
pub(in crate::threads) const SETTING: &str = "one-click-hub.json";
/// More than any setting holds; a longer file is refused.
const SETTING_MOST: u64 = 16 * 1024;
/// The places of `bwrap`, never looked up on the `PATH` of a run.
const BWRAP: [&str; 3] = [
    "/usr/bin/bwrap",
    "/bin/bwrap",
    "/run/current-system/sw/bin/bwrap",
];
/// The wall of macOS, as the jobs of the daemon use it.
const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";
/// The folders whose whole content is Anima's: the wall covers them, not only the hub root.
const ANIMA_FOLDERS: [&str; 2] = ["anima", "ing.anima.desktop"];
/// The socket of PostgreSQL in the socket folder of the hub.
const DATABASE_SOCKET: &str = ".s.PGSQL.5432";

/// Why a start gets no wall and does not start. It names no path (LOG-007).
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(in crate::threads) enum WallError {
    #[error("the setting of the one-click hub does not read")]
    Setting,
    #[error("a folder of the one-click hub is missing")]
    Missing,
    #[error("the wall program is missing")]
    NoProgram,
    /// Ubuntu from version 24.04 refuses it through `AppArmor` (`apparmor_restrict_unprivileged_userns`).
    #[error(
        "the wall cannot start on this computer: the system refuses bwrap a user namespace \
         (on Ubuntu, AppArmor restricts them; see the notes of the one-click hub on AppArmor)"
    )]
    #[cfg_attr(
        all(not(target_os = "linux"), not(test)),
        expect(
            dead_code,
            reason = "only Linux starts bwrap; the tests of each system build the message"
        )
    )]
    NoNamespace,
}

/// The folders of the one-click hub, as `anima-local-hub` wrote them.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::threads) struct HubPaths {
    root: PathBuf,
    socket_folder: PathBuf,
}

/// The wall of one start, with each path real and present.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::threads) struct Wall {
    program: PathBuf,
    /// Empty to the run (Linux) or denied (macOS).
    hidden: Vec<PathBuf>,
    /// Read only to the run: the setting itself.
    fixed: Vec<PathBuf>,
    /// The sockets that the run may not connect to (macOS).
    sockets: Vec<PathBuf>,
}

/// Pure: the setting, or `None` for a setting that is not two absolute, plain folders.
pub(super) fn parse(bytes: &[u8]) -> Option<HubPaths> {
    let paths: HubPaths = serde_json::from_slice(bytes).ok()?;
    let plain = |path: &Path| {
        path.is_absolute()
            && path.parent().is_some()
            && !path.components().any(|part| part == Component::ParentDir)
    };
    (plain(&paths.root) && plain(&paths.socket_folder)).then_some(paths)
}

/// Pure: the folders that the wall covers for `paths`: each folder, or the Anima folder that
/// holds it (`…/anima/hub` gives `…/anima`).
pub(super) fn covered(paths: &HubPaths) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for folder in [&paths.root, &paths.socket_folder] {
        let top = folder
            .parent()
            .filter(|parent| {
                parent
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| ANIMA_FOLDERS.contains(&name))
            })
            .unwrap_or(folder);
        if !out.iter().any(|known| top.starts_with(known)) {
            out.retain(|known| !known.starts_with(top));
            out.push(top.to_path_buf());
        }
    }
    out
}

/// Pure: the sockets of the hub that a run may not connect to.
pub(super) fn sockets(paths: &HubPaths) -> Vec<PathBuf> {
    vec![
        paths.socket_folder.join(DATABASE_SOCKET),
        paths.socket_folder.join("link.sock"),
        paths.root.join("link/control.sock"),
    ]
}

/// I/O: the setting in `daemon_dir`; `None` when there is none.
///
/// # Errors
/// [`WallError::Setting`] for a link, a file that is not plain, too long or does not parse.
pub(in crate::threads) fn read(daemon_dir: &Path) -> Result<Option<HubPaths>, WallError> {
    use rustix::fs::{Mode, OFlags};
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = match rustix::fs::open(daemon_dir.join(SETTING), flags, Mode::empty()) {
        Ok(fd) => std::fs::File::from(fd),
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(_) => return Err(WallError::Setting),
    };
    if !file.metadata().is_ok_and(|found| found.is_file()) {
        return Err(WallError::Setting);
    }
    let mut bytes = Vec::new();
    file.take(SETTING_MOST + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| WallError::Setting)?;
    if bytes.len() as u64 > SETTING_MOST {
        return Err(WallError::Setting);
    }
    parse(&bytes).map(Some).ok_or(WallError::Setting)
}

/// I/O: the wall for `paths`, with the setting at `setting` read only to the run.
///
/// # Errors
/// [`WallError::Missing`] when a covered folder is not there; [`WallError::NoProgram`];
/// [`WallError::NoNamespace`] when `bwrap` cannot make its namespaces here.
pub(in crate::threads) fn build(paths: &HubPaths, setting: &Path) -> Result<Wall, WallError> {
    let macos = cfg!(target_os = "macos");
    let program = if macos {
        Some(PathBuf::from(SANDBOX_EXEC)).filter(|path| path.is_file())
    } else {
        BWRAP.iter().map(PathBuf::from).find(|path| path.is_file())
    }
    .ok_or(WallError::NoProgram)?;
    let runtime = (!macos)
        .then(|| PathBuf::from(format!("/run/user/{}", rustix::process::getuid().as_raw())))
        .and_then(|folder| std::fs::canonicalize(folder).ok());
    let mut hidden: Vec<PathBuf> = runtime.iter().cloned().collect();
    for folder in covered(paths) {
        if runtime.as_ref().is_some_and(|run| folder.starts_with(run)) {
            continue;
        }
        hidden.push(std::fs::canonicalize(&folder).map_err(|_| WallError::Missing)?);
    }
    let sockets = sockets(paths)
        .into_iter()
        .filter_map(|socket| {
            let parent = std::fs::canonicalize(socket.parent()?).ok()?;
            Some(parent.join(socket.file_name()?))
        })
        .collect();
    let fixed = std::fs::canonicalize(setting).into_iter().collect();
    #[cfg(target_os = "linux")]
    if !wall::namespaces_work(&program) {
        return Err(WallError::NoNamespace);
    }
    Ok(Wall {
        program,
        hidden,
        fixed,
        sockets,
    })
}

/// I/O: the wall of the next start of the holder in `shared`; `None` when this computer has no
/// one-click hub. A setting that a run removed leaves the folders that the holder read before.
///
/// # Errors
/// As [`read`] and [`build`].
pub(in crate::threads) fn wall_of(shared: &Mutex<Shared>) -> Result<Option<Wall>, WallError> {
    let (dir, kept) = {
        let state = locked(shared);
        (state.dir.clone(), state.hub.clone())
    };
    let daemon_dir = dir.parent().ok_or(WallError::Setting)?;
    let Some(paths) = read(daemon_dir)?.or(kept) else {
        return Ok(None);
    };
    locked(shared).hub = Some(paths.clone());
    build(&paths, &daemon_dir.join(SETTING)).map(Some)
}

/// I/O: whether the holder of the daemon in `daemon_dir` can wall its programs off now. The
/// daemon checks it when it starts the holder, so that its log says why no program starts.
///
/// # Errors
/// As [`read`] and [`build`].
pub(in crate::threads) fn check(daemon_dir: &Path) -> Result<(), WallError> {
    match read(daemon_dir)? {
        Some(paths) => build(&paths, &daemon_dir.join(SETTING)).map(drop),
        None => Ok(()),
    }
}

impl Wall {
    /// Pure: the program and the arguments that start `program` with `args` behind this wall,
    /// and the mark of the thread, which on Linux only the program carries, not the wall.
    #[must_use]
    pub(in crate::threads) fn command(
        &self,
        (program, args): (&str, &[String]),
        mark: Option<(&str, &str)>,
    ) -> (OsString, Vec<OsString>) {
        let mut words = if self.program.as_os_str() == SANDBOX_EXEC {
            wall::sandbox_exec(self)
        } else {
            wall::bwrap(self, mark)
        };
        words.push(program.into());
        words.extend(args.iter().map(OsString::from));
        (self.program.clone().into_os_string(), words)
    }

    /// Whether the mark goes through the arguments of the wall, not its environment.
    #[must_use]
    pub(in crate::threads) fn carries_the_mark(&self) -> bool {
        self.program.as_os_str() != SANDBOX_EXEC
    }
}

#[cfg(test)]
mod tests;
#[cfg(all(test, target_os = "linux"))]
mod walled_tests;
