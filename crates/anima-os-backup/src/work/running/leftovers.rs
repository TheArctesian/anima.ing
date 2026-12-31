//! What a crash or a power loss left. Each part that cannot go now stays recorded, is tried again
//! at the next start of any work, and holds back nothing else.
use std::{collections::BTreeSet, fs, path::Path};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    super::{Backup, Point, places::absent},
    failed,
};
use crate::{
    durable,
    failure::{Failure, Reason},
};

/// The end of the name of a folder that a restart removes.
pub(in crate::work) const UNFINISHED: &str = ".unfinished";

/// What must go away when the work ends, also after a power loss.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in crate::work) struct Unfinished {
    pub points: Vec<Point>,
    /// Shared folders that a restore made and did not finish.
    pub folders: BTreeSet<Uuid>,
}

impl Backup<'_> {
    /// Cleans up after a crash or a power loss.
    ///
    /// # Errors
    /// Other work is running, or the job list cannot be read.
    pub fn recover(&self) -> Result<(), Failure> {
        let _lock = self.lock()?;
        self.recover_now()
    }

    /// The caller holds the lock, so no work of this program is running.
    pub(in crate::work) fn recover_now(&self) -> Result<(), Failure> {
        let journal = self.journal()?;
        let recovered = journal.recover(self.now().unsigned_abs());
        recovered.map_err(|error| failed(&error))?;
        self.recover_points(None);
        for folder in self.unfinished().folders {
            self.recover_folder(folder);
        }
        self.recover_keys();
        let restores = fs::read_dir(self.paths.restores()).into_iter().flatten();
        for entry in restores.filter_map(Result::ok) {
            if entry.file_name().to_string_lossy().ends_with(UNFINISHED) {
                went("an unfinished restore", &removed(&entry.path()));
            }
        }
        Ok(())
    }

    /// Removes the restore points that only served a copy, of one folder or of all.
    pub(in crate::work) fn recover_points(&self, folder: Option<Uuid>) {
        let mut trouble = Ok(());
        let mut gone = self.unfinished().points;
        gone.retain(|point| {
            folder.is_none_or(|folder| point.folder == folder)
                && match self.shared.remove_point(point) {
                    Ok(()) => true,
                    failed => {
                        trouble = failed;
                        false
                    }
                }
        });
        // One line for all, because each start tries them again.
        went("a point of a copy", &trouble);
        self.no_longer_left(!gone.is_empty(), |left| {
            left.points.retain(|point| !gone.contains(point));
        });
    }

    /// Erases a shared folder that a restore did not finish.
    pub(in crate::work) fn recover_folder(&self, folder: Uuid) {
        let gone = went("a folder of a restore", &self.shared.erase(folder));
        self.no_longer_left(gone, |left| {
            left.folders.remove(&folder);
        });
    }

    /// Removes what a program that was killed left of a typed key. The keys of adopted places stay.
    fn recover_keys(&self) {
        let keys = fs::read_dir(self.paths.typed_keys()).into_iter().flatten();
        for key in keys.filter_map(Result::ok) {
            if !key.file_name().to_string_lossy().ends_with(".password") {
                went("a typed key", &absent(&key.path()));
            }
        }
    }

    /// Stored before the thing exists, so that a power loss leaves nothing unknown.
    pub(in crate::work) fn left_behind(
        &self,
        change: impl FnOnce(&mut Unfinished),
    ) -> Result<(), Failure> {
        let mut left = self.unfinished();
        change(&mut left);
        durable::write(&self.paths.unfinished(), &left)
    }

    /// When this cannot be stored, the next start asks again for a thing that is gone. That
    /// counts as done.
    fn no_longer_left(&self, changed: bool, change: impl FnOnce(&mut Unfinished)) {
        if changed {
            went("the list of leftovers", &self.left_behind(change));
        }
    }

    /// A list that cannot be read must not end all copies. The folders program drops an old point
    /// of a copy by itself, and an unfinished folder of a restore stays for a person to see.
    fn unfinished(&self) -> Unfinished {
        let left = durable::read(&self.paths.unfinished());
        went("the list of leftovers", &left);
        left.unwrap_or_default()
    }
}

fn removed(path: &Path) -> Result<(), Failure> {
    let gone = if path.is_dir() && !path.is_symlink() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    gone.map_err(|_| Failure::internal("An unfinished restore could not be removed."))
}

fn went<T>(what: &str, result: &Result<T, Failure>) -> bool {
    if let Err(failure) = result {
        let reason = Reason::word(failure.reason);
        eprintln!("anima-os-backup: {what} stays for now: {reason}: {failure}");
    }
    result.is_ok()
}
