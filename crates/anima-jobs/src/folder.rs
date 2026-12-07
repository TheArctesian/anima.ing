//! The job folder of one attempt: the one path of the computer that its container sees. Only the
//! user of the jobs can open it (0700). The runtime removes it after each job and after a stop
//! (PRO-066), as a job can take the rights of its own files away.

use std::{
    fs::{self, DirBuilder, OpenOptions, Permissions},
    io::{self, Write as _},
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _},
    path::{Path, PathBuf},
};

use daemon_core::work::{socket::Purpose, steps::SECRETS};
use uuid::Uuid;
use zeroize::Zeroizing;

/// The folder of the job folders, under the root of the jobs program.
pub const JOBS: &str = "jobs";

/// The file that the program writes when the cgroup of the container holds; the steps wait for it.
pub const PLACED: &str = ".anima/placed";

/// The first lines of each script of steps: nothing of the job runs before the program has checked
/// the cgroup of the container (SF-417).
pub const GATE: &str = "while [ ! -e /work/.anima/placed ]; do sleep 0.2; done\n";

#[derive(Debug)]
pub struct Folder {
    path: PathBuf,
}

fn directory(path: &Path) -> io::Result<()> {
    DirBuilder::new().mode(0o700).create(path)
}

pub(crate) fn private_file(path: &Path, mode: u32, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

impl Folder {
    /// Makes the folder of an attempt with its steps. It must not exist: a folder of an earlier
    /// attempt is removed at the start of the program (PRO-066).
    ///
    /// # Errors
    /// When a part of the folder cannot be made.
    pub fn make(root: &Path, id: Uuid, attempt: u32, steps: &str) -> io::Result<Self> {
        let jobs = root.join(JOBS);
        match directory(&jobs) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
            _ => fs::set_permissions(&jobs, Permissions::from_mode(0o700))?,
        }
        let path = jobs.join(format!("{}-{attempt}", id.simple()));
        directory(&path)?;
        let folder = Self { path };
        directory(&folder.path.join(".anima"))?;
        directory(&folder.path.join(SECRETS))?;
        directory(&folder.path.join("home"))?;
        let script = format!("{GATE}{steps}");
        private_file(&folder.path.join(".anima/steps"), 0o400, script.as_bytes())?;
        Ok(folder)
    }

    /// Lets the steps run: the cgroup of the container holds.
    ///
    /// # Errors
    /// When the file cannot be written.
    pub fn placed(&self) -> io::Result<()> {
        private_file(&self.path.join(PLACED), 0o400, b"")
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes the value of one secret where its step reads it, for the user of the jobs only
    /// (K10 Section 8). The value never goes on a command line or in a log.
    ///
    /// # Errors
    /// When the file cannot be written, or exists.
    pub fn secret(&self, purpose: Purpose, value: &Zeroizing<Vec<u8>>) -> io::Result<()> {
        let path = self.path.join(SECRETS).join(purpose.as_str());
        private_file(&path, 0o600, value)
    }

    /// The bytes of the files in the folder. A job can make a file faster than a walk reads it,
    /// so this is a limit that the program checks again and again, not a quota (`SF-415`).
    /// The walk runs on a thread of its own, so that a deep folder holds back no other task.
    pub async fn bytes(&self) -> u64 {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || bytes_under(&path))
            .await
            .unwrap_or(0)
    }
}

/// A walk with its own list, as a job can make folders deeper than a stack. A link is never
/// followed.
#[must_use]
pub fn bytes_under(path: &Path) -> u64 {
    let mut total = 0_u64;
    let mut open = vec![path.to_path_buf()];
    while let Some(folder) = open.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => open.push(entry.path()),
                Ok(kind) if kind.is_file() => {
                    let bytes = entry.metadata().map_or(0, |metadata| metadata.len());
                    total = total.saturating_add(bytes);
                }
                _ => {}
            }
        }
    }
    total
}

/// The names of the job folders under the root, also of a program that stopped (PRO-066).
#[must_use]
pub fn leftovers(root: &Path) -> Vec<PathBuf> {
    fs::read_dir(root.join(JOBS)).map_or_else(
        |_| Vec::new(),
        |entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect()
        },
    )
}
