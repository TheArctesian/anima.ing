//! The parts of a copy, brought together at fixed paths and taken away again.
use std::{fs, path::PathBuf};

use super::super::{
    Backup,
    sources::{Source, left_out},
};
use crate::{
    durable,
    failure::{Failure, Reason},
    manifest::{LeftOut, Manifest, Part},
};

/// The folder with the files in each copy. The list of contents is beside it.
pub(in crate::work) const FILES: &str = "files";

/// The parts of one copy at their fixed paths.
pub(super) struct Staged {
    pub manifest: Manifest,
    pub folder: PathBuf,
}

impl Backup<'_> {
    /// Brings the parts of a copy to the same paths each time, so that restic finds files that
    /// did not change.
    pub(super) fn stage(&self, source: &Source) -> Result<Staged, Failure> {
        let folder = self.stage_folder(source);
        let files = folder.join(FILES);
        let part = Part {
            name: FILES.into(),
            bytes: source
                .folder
                .as_ref()
                .and_then(|folder| folder.used_bytes)
                .unwrap_or_default(),
        };
        let mut left_out = left_out(&source.thing);
        if let Some(shared) = &source.folder {
            durable::folder(&files)?;
            let made = self.shared.add_point(shared.id)?;
            self.left_behind(|left| left.points.push(made.clone()))?;
            if !self.shared.is_complete(&made)? {
                left_out.push(LeftOut {
                    name: "separate volumes inside the folder".into(),
                    why: "A snapshot of the folder does not hold them.".into(),
                    intended: false,
                });
            }
            self.host
                .show(&self.shared.point_path(shared, &made), &files)?;
        } else {
            self.write_settings(&files)?;
        }
        Ok(Staged {
            manifest: Manifest::new(source.thing.clone(), vec![part], left_out),
            folder,
        })
    }

    /// Removes the restore point of the copy, also when only a part of the staging was done.
    pub(super) fn unstage(&self, source: &Source) -> Result<(), Failure> {
        let files = self.stage_folder(source).join(FILES);
        if source.folder.is_some() {
            // It is not there when the staging ended early.
            let _ = self.host.unmount(&files);
        } else {
            let _ = fs::remove_dir_all(&files);
        }
        // A point that is busy now goes away at the next start.
        match self.recover_points() {
            Err(failure) if failure.reason == Reason::Busy => Ok(()),
            result => result,
        }
    }

    fn stage_folder(&self, source: &Source) -> PathBuf {
        let name = source.thing.to_string();
        let (kind, id) = name.split_once(':').unwrap_or((&name, ""));
        self.paths.source().join(kind).join(id)
    }
}
