//! What a failed test found. Another test samples other files and reads other contents, so it can
//! pass by chance. For that reason the next test first looks at exactly the same things again.
use std::{fs, path::Path};

use super::{super::running::Running, trial::TWELFTHS};
use crate::{
    failure::{Failure, Reason},
    restic::{Repository, Restored, StoredCopy},
    state::{SomeFiles, Suspect},
};

/// Restores the files, and compares what is then on the disk with the list of the copy.
pub(super) fn bring_back(
    (repository, files): (&Repository<'_>, &SomeFiles),
    into: &Path,
    running: &mut Running,
) -> Result<Restored, Failure> {
    let from = (&files.copy, files.folder.as_str());
    let restored = repository.try_restore((from, files.only.clone()), into, &mut |step| {
        running.show(step);
    })?;
    if (restored.files, restored.bytes) != (files.files, files.bytes) {
        return Err(Reason::CheckFailed.into());
    }
    fs::remove_dir_all(into)
        .map_err(|_| Failure::internal("The test files could not be removed."))?;
    Ok(restored)
}

pub(super) fn look_again(
    (repository, copies): (&Repository<'_>, &[StoredCopy]),
    (suspect, room): (&Suspect, u64),
    into: &Path,
    running: &mut Running,
) -> Result<(), Failure> {
    match suspect {
        Suspect::Part(part) => repository.check((*part, TWELFTHS)),
        Suspect::Files(files) if copies.iter().any(|copy| copy.copy == files.copy) => {
            if files.bytes > room {
                return Err(Reason::NoSpace.into());
            }
            bring_back((repository, files), into, running).map(drop)
        }
        // The copy is gone, but others can hold the same contents.
        Suspect::Files(_) => repository.check((1, 1)),
    }
}
