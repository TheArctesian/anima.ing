//! Bring one file or folder of a copy back, always beside the live files.
use std::{ffi::OsString, fs, io, os::unix::fs::DirBuilderExt as _, path::Path};

use super::{
    HOUR, Repository, Request, UNEXPECTED, clean, done,
    report::{self, Progress, Restored},
};
use crate::{
    failure::{Failure, Reason},
    thing::CopyId,
};

/// What a restore takes from a copy.
struct Wanted<'a> {
    copy: &'a CopyId,
    folder: &'a Path,
    /// Paths below the folder. With none, everything in it.
    only: Vec<String>,
    /// Read each file again and compare it with the copy.
    compare: bool,
}

impl Repository<'_> {
    /// Restores one file or folder of a copy into `beside`, which must not exist yet. A restore
    /// that does not finish leaves nothing behind.
    ///
    /// # Errors
    /// `beside` exists, the path is not in the copy, or restic could not restore all of it.
    pub fn restore(
        &self,
        (copy, path): (&CopyId, &str),
        beside: &Path,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<Restored, Failure> {
        let whole = clean(path)?;
        let name = whole.file_name().and_then(|name| name.to_str());
        let wanted = Wanted {
            copy,
            folder: whole.parent().unwrap_or(whole),
            only: name.map(|name| format!("/{name}")).into_iter().collect(),
            compare: false,
        };
        self.restore_new(&wanted, beside, &mut || {
            self.look((copy, path), &mut |_| ())?;
            self.restore_into(&wanted, beside, progress)?;
            // restic also succeeds when it restored nothing.
            if name.is_some_and(|name| fs::symlink_metadata(beside.join(name)).is_err()) {
                return Err(UNEXPECTED);
            }
            Ok(())
        })
    }

    /// Restores these files of `folder`, or all of them, and compares each with the copy.
    ///
    /// # Errors
    /// `beside` exists, or restic could not restore all of it or found a difference.
    pub fn try_restore(
        &self,
        ((copy, folder), only): ((&CopyId, &str), Vec<String>),
        beside: &Path,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<Restored, Failure> {
        let wanted = Wanted {
            copy,
            folder: clean(folder)?,
            only,
            compare: true,
        };
        self.restore_new(&wanted, beside, &mut || {
            self.restore_into(&wanted, beside, progress)
        })
    }

    fn restore_new(
        &self,
        wanted: &Wanted<'_>,
        beside: &Path,
        work: &mut dyn FnMut() -> Result<(), Failure>,
    ) -> Result<Restored, Failure> {
        if !beside.is_absolute() {
            return Err(Failure::refused("The folder to restore into is not valid."));
        }
        for path in &wanted.only {
            clean(path)?;
        }
        self.ready()?;
        new_folder(beside)?;
        let restored = work().and_then(|()| {
            on_disk(beside)
                .map_err(|_| Failure::internal("The restored files could not be counted."))
        });
        if restored.is_err() {
            fs::remove_dir_all(beside).map_err(|_| {
                Failure::internal("The restore failed and its folder could not be removed.")
            })?;
        }
        restored
    }

    fn restore_into(
        &self,
        wanted: &Wanted<'_>,
        beside: &Path,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<(), Failure> {
        let mut arguments: Vec<OsString> = vec![
            "restore".into(),
            format!("{}:{}", wanted.copy, wanted.folder.display()).into(),
            "--target".into(),
            beside.into(),
            "--overwrite".into(),
            "never".into(),
        ];
        if wanted.compare {
            arguments.push("--verify".into());
        }
        for path in &wanted.only {
            arguments.extend(["--include".into(), literal(path).into()]);
        }
        let request = Request {
            limit: 24 * HOUR,
            ..Request::read(arguments)
        };
        let ended = self.run(request, &mut |line| {
            if let Some(step) = report::progress(line) {
                progress(step);
            }
        })?;
        if ended.stopped.is_none() && !ended.complaints.no_space && ended.complaints.errors > 0 {
            return Err(Reason::Incomplete.into());
        }
        done(&ended, Reason::Incomplete)
    }
}

/// Counts the files and links below a folder. restic counts folders too.
fn on_disk(folder: &Path) -> io::Result<Restored> {
    let (mut found, mut folders) = (Restored::default(), vec![folder.to_owned()]);
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                folders.push(entry.path());
            } else if kind.is_file() {
                found.files += 1;
                found.bytes += entry.metadata()?.len();
            } else {
                found.files += u64::from(kind.is_symlink());
            }
        }
    }
    Ok(found)
}

/// The pattern that matches exactly this path.
fn literal(path: &str) -> String {
    let mut pattern = String::with_capacity(path.len());
    for letter in path.chars() {
        if matches!(letter, '*' | '?' | '[' | ']' | '\\') {
            pattern.push('\\');
        }
        pattern.push(letter);
    }
    pattern
}

fn new_folder(folder: &Path) -> Result<(), Failure> {
    fs::DirBuilder::new()
        .mode(0o700)
        .create(folder)
        .map_err(|error| match error.kind() {
            io::ErrorKind::AlreadyExists => {
                Failure::refused("The folder to restore into already exists.")
            }
            io::ErrorKind::StorageFull => Reason::NoSpace.into(),
            _ => Failure::internal("The folder to restore into could not be made."),
        })
}
