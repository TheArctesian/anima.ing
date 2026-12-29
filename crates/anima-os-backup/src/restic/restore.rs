//! Bring one file or folder of a copy back, always beside the live files.
use std::{ffi::OsString, fs, io, os::unix::fs::DirBuilderExt as _, path::Path};

use super::{HOUR, Repository, Request, UNEXPECTED, clean, done};
use crate::{
    failure::{Failure, Reason},
    report::{self, Progress, RestoreSummary, Restored},
    thing::CopyId,
};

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
        if !beside.is_absolute() {
            return Err(Failure::refused("The folder to restore into is not valid."));
        }
        clean(path)?;
        self.ready()?;
        new_folder(beside)?;
        let restored = self
            .look((copy, path), &mut |_| ())
            .and_then(|()| self.restore_into((copy, Path::new(path)), beside, progress));
        if restored.is_err() {
            fs::remove_dir_all(beside).map_err(|_| {
                Failure::internal("The restore failed and its folder could not be removed.")
            })?;
        }
        restored
    }

    fn restore_into(
        &self,
        (copy, path): (&CopyId, &Path),
        beside: &Path,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<Restored, Failure> {
        let name = path.file_name().and_then(|name| name.to_str());
        let parent = path.parent().unwrap_or(path);
        let mut arguments: Vec<OsString> = vec![
            "restore".into(),
            format!("{copy}:{}", parent.display()).into(),
            "--target".into(),
            beside.into(),
            "--overwrite".into(),
            "never".into(),
        ];
        if let Some(name) = name {
            arguments.extend(["--include".into(), format!("/{}", literal(name)).into()]);
        }
        let request = Request {
            limit: 24 * HOUR,
            ..Request::short(arguments)
        };
        let mut summary = None;
        let ended = self.run(request, &mut |line| {
            if let Some(step) = report::progress(line) {
                progress(step);
            } else if let Some(found) = report::message::<RestoreSummary>(line, "summary") {
                summary = Some(found);
            }
        })?;
        if ended.stopped.is_none() && !ended.complaints.no_space && ended.complaints.errors > 0 {
            return Err(Reason::Incomplete.into());
        }
        done(&ended, Reason::Incomplete)?;
        let summary: RestoreSummary = summary.ok_or(UNEXPECTED)?;
        // restic also succeeds when it restored nothing.
        if name.is_some_and(|name| fs::symlink_metadata(beside.join(name)).is_err()) {
            return Err(UNEXPECTED);
        }
        Ok(Restored {
            files: summary.files_restored,
            bytes: summary.bytes_restored,
        })
    }
}

/// The pattern that matches exactly this name.
fn literal(name: &str) -> String {
    let mut pattern = String::with_capacity(name.len());
    for letter in name.chars() {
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
