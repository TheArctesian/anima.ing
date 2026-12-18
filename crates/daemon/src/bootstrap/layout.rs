//! The places that the bootstrap reads and writes: the layout of the second unit that the U3
//! system-unit record measured, which `update::layout` of task U6-daemon detects (U29), and the
//! journal of the bootstrap.
//!
//! | Path | Who writes it |
//! | --- | --- |
//! | `/usr/local/lib/anima-daemon/anima-daemon` and `anima-daemon.updater` (one file, two names) | the bootstrap once, then only the second unit |
//! | `/etc/systemd/system/anima-daemon.service`, `anima-daemon-update.service`, `anima-daemon-update.path` | the bootstrap |
//! | `/var/lib/anima-daemon/` | only the daemon: the bootstrap never writes there |
//! | `/var/lib/anima-daemon-bootstrap/` (mode 0700, root) | only the bootstrap: its journal and the copy of the legacy unit |
//! | `/var/lib/anima-daemon-bootstrap-release/` (mode 0700, the daemon's account) | the fetch of a release, during one run; root checks it, then removes it |

use std::path::{Path, PathBuf};

/// The system account of the daemon unit (MET-019).
pub const ACCOUNT: &str = "anima-daemon";
/// The unit file names below the folder of the system units.
pub const DAEMON_UNIT: &str = "anima-daemon.service";
pub const UPDATE_UNIT: &str = "anima-daemon-update.service";
pub const UPDATE_PATH: &str = "anima-daemon-update.path";

/// The folders of one machine. [`Paths::system`] on a machine; a test puts each below one root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths {
    /// The programs of the second unit.
    pub programs: PathBuf,
    /// The daemon's own folder, which the bootstrap keeps as it is (ROL-018).
    pub home: PathBuf,
    /// The folder of the system units of systemd.
    pub units: PathBuf,
    /// The state folder of the second unit (`StateDirectory=` of its unit).
    pub update_state: PathBuf,
    /// The bootstrap's own folder.
    pub own: PathBuf,
    /// The folder that the account of the daemon fills with a fetched release, for this run only.
    pub fetched: PathBuf,
}

impl Paths {
    #[must_use]
    pub fn system() -> Self {
        Self {
            programs: PathBuf::from("/usr/local/lib/anima-daemon"),
            home: PathBuf::from("/var/lib/anima-daemon"),
            units: PathBuf::from("/etc/systemd/system"),
            update_state: PathBuf::from("/var/lib/anima-daemon-update"),
            own: PathBuf::from("/var/lib/anima-daemon-bootstrap"),
            fetched: PathBuf::from("/var/lib/anima-daemon-bootstrap-release"),
        }
    }

    /// The same folders below `root`, for a test.
    #[must_use]
    pub fn below(root: &Path) -> Self {
        Self {
            programs: root.join("programs"),
            home: root.join("home"),
            units: root.join("units"),
            update_state: root.join("update"),
            own: root.join("bootstrap"),
            fetched: root.join("fetched"),
        }
    }

    /// The program that the daemon unit starts after the bootstrap.
    #[must_use]
    pub fn current(&self) -> PathBuf {
        self.programs.join("anima-daemon")
    }

    /// The program that the second unit runs: the last version that passed its check (ROL-015).
    #[must_use]
    pub fn updater(&self) -> PathBuf {
        self.programs.join("anima-daemon.updater")
    }

    #[must_use]
    pub fn unit(&self, name: &str) -> PathBuf {
        self.units.join(name)
    }

    /// The folder of the drop-in files of the daemon unit.
    #[must_use]
    pub fn drop_ins(&self) -> PathBuf {
        self.units.join(format!("{DAEMON_UNIT}.d"))
    }

    /// The mark of the daemon's own check (ROL-029), which a daemon with the update function
    /// writes after the first push that the hub accepts: `<version> <INVOCATION_ID>`.
    #[must_use]
    pub fn mark(&self) -> PathBuf {
        self.home.join("check/good")
    }

    #[must_use]
    pub fn journal(&self) -> PathBuf {
        self.own.join("journal.json")
    }

    /// The copy of the legacy daemon unit, which a rollback puts back.
    #[must_use]
    pub fn legacy_unit(&self) -> PathBuf {
        self.own.join("anima-daemon.service.legacy")
    }

    #[must_use]
    pub fn lock(&self) -> PathBuf {
        self.own.join("lock")
    }
}
