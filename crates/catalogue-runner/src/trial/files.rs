//! The files of one test, which only the user of the runner can read.

use std::{
    fs::{self, DirBuilder, OpenOptions},
    io::{self, Write as _},
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    path::{Path, PathBuf},
};

use crate::prepare::Prepared;

/// The folder of the bind mounts, below the folder of the test.
pub(super) const BINDS: &str = "binds";

pub(super) struct Files {
    folder: PathBuf,
    final_form: PathBuf,
}

pub(super) fn final_form_of(folder: &Path) -> PathBuf {
    folder.join("final-form.json")
}

/// Whether `folder` is gone. A link in it is deleted and never followed.
pub(super) fn deleted(folder: &Path) -> bool {
    match fs::remove_dir_all(folder) {
        Ok(()) => true,
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    }
}

impl Files {
    pub(super) fn written(folder: &Path, prepared: &Prepared) -> io::Result<Self> {
        let mut private = DirBuilder::new();
        private.recursive(true).mode(0o700);
        private.create(folder)?;
        for bind in &prepared.binds {
            private.create(folder.join(BINDS).join(bind))?;
        }
        let files = Self {
            folder: folder.to_owned(),
            final_form: final_form_of(folder),
        };
        write(&files.final_form, prepared.final_form.as_bytes())?;
        Ok(files)
    }

    pub(super) fn folder(&self) -> &Path {
        &self.folder
    }

    pub(super) fn final_form(&self) -> &Path {
        &self.final_form
    }

    /// The file that goes into each volume.
    pub(super) fn marker(&self, content: &str) -> io::Result<PathBuf> {
        let path = self.folder.join("marker");
        write(&path, content.as_bytes())?;
        Ok(path)
    }

    /// Where a file that comes back from a volume goes.
    pub(super) fn returned(&self) -> PathBuf {
        self.folder.join("returned")
    }
}

fn write(path: &Path, content: &[u8]) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?
        .write_all(content)
}
