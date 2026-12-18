//! The places that the bootstrap reads and writes: the layout of the second unit
//! (`update::layout`, task U6-daemon), which the daemon then finds (U29), and the bootstrap's own
//! journal.
//!
//! | Path | Who writes it |
//! | --- | --- |
//! | `/usr/local/lib/anima-daemon/anima-daemon` and `anima-daemon.updater` (one file, two names) | the bootstrap once, then only the second unit |
//! | `/etc/systemd/system/anima-daemon.service`, `anima-daemon-update.service`, `anima-daemon-update.path` | the bootstrap |
//! | `/var/lib/anima-daemon/` | only the daemon: the bootstrap never writes there |
//! | `/var/lib/anima-daemon-bootstrap/` (mode 0700, root) | only the bootstrap: its journal and the copy of the legacy unit |
//! | `/var/lib/anima-daemon-bootstrap-release/` (mode 0700, the daemon's account) | the fetch of a release, during one run; root checks it, then removes it |

use std::path::{Path, PathBuf};

use crate::update::MARK_FILE;
use crate::update::layout::Layout;
pub(crate) use crate::update::layout::{DAEMON_UNIT, UPDATE_PATH_FILE, UPDATE_UNIT_FILE};

/// The system account of the daemon unit (MET-019).
pub const ACCOUNT: &str = "anima-daemon";

/// The folders of one machine. [`Paths::system`] on a machine; a test puts each below one root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths {
    /// The folders of the second unit: its programs, its state, the units, and the daemon's
    /// folders of the request and of the check mark.
    pub update: Layout,
    /// The daemon's own folder, which the bootstrap keeps as it is (ROL-018): the folder of the
    /// request and of the check mark of `update`.
    pub home: PathBuf,
    /// The bootstrap's own folder.
    pub own: PathBuf,
    /// The folder that the account of the daemon fills with a fetched release, for this run only.
    pub fetched: PathBuf,
}

impl Paths {
    #[must_use]
    pub fn system() -> Self {
        Self::of(
            Layout::system(),
            PathBuf::from("/var/lib/anima-daemon-bootstrap"),
            PathBuf::from("/var/lib/anima-daemon-bootstrap-release"),
        )
    }

    /// The same folders below `root`, for a test.
    #[must_use]
    pub fn below(root: &Path) -> Self {
        Self::of(
            Layout::below(root),
            root.join("bootstrap"),
            root.join("fetched"),
        )
    }

    fn of(update: Layout, own: PathBuf, fetched: PathBuf) -> Self {
        let home = update
            .inbox
            .parent()
            .map_or_else(PathBuf::new, Path::to_path_buf);
        Self {
            update,
            home,
            own,
            fetched,
        }
    }

    /// The program that the daemon unit starts after the bootstrap.
    #[must_use]
    pub fn current(&self) -> PathBuf {
        self.update.current()
    }

    /// The program that the second unit runs: the last version that passed its check (ROL-015).
    #[must_use]
    pub fn updater(&self) -> PathBuf {
        self.update.updater()
    }

    #[must_use]
    pub fn unit(&self, name: &str) -> PathBuf {
        self.update.units.join(name)
    }

    /// The folder of the drop-in files of the daemon unit.
    #[must_use]
    pub fn drop_ins(&self) -> PathBuf {
        self.update.units.join(format!("{DAEMON_UNIT}.d"))
    }

    /// The mark of the daemon's own check (ROL-029), which a daemon with the update function
    /// writes after the first push that the hub accepts.
    #[must_use]
    pub fn mark(&self) -> PathBuf {
        self.update.check.join(MARK_FILE)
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
