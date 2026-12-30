//! The parts of a copy, brought together at fixed paths and taken away again.
use std::{fs, path::PathBuf};

use uuid::Uuid;

use super::super::{
    Backup, Point,
    sources::{PEOPLE, Source, left_out},
};
use crate::{
    durable,
    failure::Failure,
    manifest::{LeftOut, Manifest, Part},
};

/// The folder with the files in each copy. The list of contents is beside it.
pub(in crate::work) const FILES: &str = "files";

/// The parts of one copy at their fixed paths.
pub(super) struct Staged {
    pub manifest: Manifest,
    pub folder: PathBuf,
    /// What restic reads.
    pub paths: Vec<PathBuf>,
}

impl Backup<'_> {
    /// Brings the parts of a copy to the same paths each time, so that restic finds files that
    /// did not change.
    pub(super) fn stage(&self, source: &Source) -> Result<Staged, Failure> {
        let folder = self.stage_folder(source);
        let files = folder.join(FILES);
        let mut paths = vec![files.clone()];
        let mut parts = vec![Part {
            name: FILES.into(),
            bytes: source
                .folder
                .as_ref()
                .and_then(|folder| folder.used_bytes)
                .unwrap_or_default(),
        }];
        let mut left_out = left_out(&source.thing);
        if let Some(shared) = &source.folder {
            durable::folder(&files)?;
            let point = Point {
                folder: shared.id,
                point: Uuid::now_v7(),
            };
            self.left_behind(|left| left.points.push(point.clone()))?;
            if !self.shared.add_point(&point)? {
                left_out.push(LeftOut {
                    name: "separate volumes inside the folder".into(),
                    why: "A snapshot of the folder does not hold them.".into(),
                    intended: false,
                });
            }
            self.host
                .show(&self.shared.point_path(shared, &point), &files)?;
        } else {
            self.write_settings(&files)?;
            if self.has_people() {
                // restic reads the record itself, so that no second file holds the keys.
                paths.push(self.paths.people.clone());
                parts.push(Part {
                    name: PEOPLE.into(),
                    bytes: 0,
                });
            }
        }
        Ok(Staged {
            manifest: Manifest::new(source.thing.clone(), parts, left_out),
            folder,
            paths,
        })
    }

    /// Removes the restore point of the copy, also when only a part of the staging was done.
    pub(super) fn unstage(&self, source: &Source) {
        let files = self.stage_folder(source).join(FILES);
        if let Some(shared) = &source.folder {
            // It is not there when the staging ended early.
            let _ = self.host.unmount(&files);
            self.recover_points(Some(shared.id));
        } else {
            let _ = fs::remove_dir_all(&files);
        }
    }

    fn stage_folder(&self, source: &Source) -> PathBuf {
        let name = source.thing.to_string();
        let (kind, id) = name.split_once(':').unwrap_or((&name, ""));
        self.paths.source().join(kind).join(id)
    }
}
