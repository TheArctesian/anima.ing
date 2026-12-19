//! Where the two units of ROL-015 keep their files, and whether this machine has the second unit
//! (the `updater` of K8 Section 4: `unit`, `none` or `anima_os`).
//!
//! The layout is the one that the U3 system-unit record measured:
//!
//! | Path | Who writes it |
//! | --- | --- |
//! | `/usr/local/lib/anima-daemon/anima-daemon` | only the second unit (`ReadWritePaths=`) |
//! | `/usr/local/lib/anima-daemon/anima-daemon.previous` | the same: the previous version (ROL-017) |
//! | `/usr/local/lib/anima-daemon/anima-daemon.updater` | the same: a hard link to the last version that passed its check |
//! | `/var/lib/anima-daemon/update/` | the daemon: the request, the record, its signature and the file |
//! | `/var/lib/anima-daemon/check/good` | the daemon: its version and its `INVOCATION_ID` after its check |
//! | `/var/lib/anima-daemon-update/` | only the second unit (`StateDirectory=`) |

use std::path::{Path, PathBuf};

/// The name of the daemon unit, which the second unit restarts.
pub const DAEMON_UNIT: &str = "anima-daemon.service";
/// The file name of the second unit and of its path unit below the folder of the system units.
pub const UPDATE_UNIT_FILE: &str = "anima-daemon-update.service";
pub const UPDATE_PATH_FILE: &str = "anima-daemon-update.path";

/// The folders of the two units. [`Layout::system`] in a running daemon; a test puts each folder
/// below one temporary root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The programs: the current, the previous and the updater.
    pub programs: PathBuf,
    /// The daemon's own folder of the request (mode 0700, owner `anima-daemon`).
    pub inbox: PathBuf,
    /// The daemon's own folder of the check mark.
    pub check: PathBuf,
    /// The state of the second unit, which only it writes.
    pub own: PathBuf,
    /// The folder of the system units of systemd.
    pub units: PathBuf,
}

impl Layout {
    #[must_use]
    pub fn system() -> Self {
        Self {
            programs: PathBuf::from("/usr/local/lib/anima-daemon"),
            inbox: PathBuf::from("/var/lib/anima-daemon/update"),
            check: PathBuf::from("/var/lib/anima-daemon/check"),
            own: PathBuf::from("/var/lib/anima-daemon-update"),
            units: PathBuf::from("/etc/systemd/system"),
        }
    }

    /// The same folders below `root`, for a test.
    #[must_use]
    pub fn below(root: &Path) -> Self {
        Self {
            programs: root.join("programs"),
            inbox: root.join("daemon/update"),
            check: root.join("daemon/check"),
            own: root.join("own"),
            units: root.join("units"),
        }
    }

    #[must_use]
    pub fn current(&self) -> PathBuf {
        self.programs.join("anima-daemon")
    }

    #[must_use]
    pub fn previous(&self) -> PathBuf {
        self.programs.join("anima-daemon.previous")
    }

    /// The previous version, kept aside while a new version is checked, so that a failed try
    /// leaves the machine with the previous version that it had before (ROL-017).
    #[must_use]
    pub fn older(&self) -> PathBuf {
        self.programs.join("anima-daemon.older")
    }

    /// The file that the second unit runs: the last version that passed its check (ROL-015).
    #[must_use]
    pub fn updater(&self) -> PathBuf {
        self.programs.join("anima-daemon.updater")
    }

    /// The file of the switch at the machine (ROL-028): present means that updates are off. It is
    /// in the folder of the second unit, so only root sets it and the hub cannot set it on.
    #[must_use]
    pub fn off(&self) -> PathBuf {
        self.own.join("off")
    }

    /// The mark that a replacement waits or runs: the second unit starts at the next start of
    /// the machine while it exists (`ConditionPathExists=` of the unit).
    #[must_use]
    pub fn pending(&self) -> PathBuf {
        self.own.join("pending")
    }
}

/// What the daemon sees of its own installation at its start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installation<'a> {
    /// The program that runs, with its links resolved; `None` when it cannot be read.
    pub program: Option<&'a Path>,
    /// The home of the daemon.
    pub home: &'a Path,
}

/// Whether the second unit of ROL-015 replaces this program (the `unit` updater of K8 Section 4).
///
/// True only for the layout above: the daemon runs from the program folder of `layout`, with the
/// home of the system unit, and both files of the second unit (the service and its path unit) are
/// installed. A user service, a daemon started by hand, a daemon in `/usr/local/bin` from before
/// U28 and a machine whose second unit is missing are each `false`: only a person replaces their
/// program (ROL-044). `exists` reads the file system, so a test gives its own.
#[must_use]
pub fn second_unit(
    layout: &Layout,
    found: &Installation<'_>,
    exists: impl Fn(&Path) -> bool,
) -> bool {
    let home = layout.inbox.parent();
    found.program == Some(layout.current().as_path())
        && home == Some(found.home)
        && exists(&layout.units.join(UPDATE_UNIT_FILE))
        && exists(&layout.units.join(UPDATE_PATH_FILE))
}

/// The release target of this program (OD-ROL-8); `None` where no daemon release exists.
#[must_use]
pub const fn own_target() -> Option<release_record::Target> {
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some(release_record::Target::LinuxX8664)
    } else {
        None
    }
}

/// The K8 text of a target.
#[must_use]
pub const fn target_text(target: release_record::Target) -> &'static str {
    match target {
        release_record::Target::LinuxX8664 => "linux-x86_64",
        release_record::Target::DarwinUniversal => "darwin-universal",
    }
}
