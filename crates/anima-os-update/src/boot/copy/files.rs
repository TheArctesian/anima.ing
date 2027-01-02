//! The files that one system needs on a boot partition, and their order.
use crate::{Result, state};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// The same name as on the partition where updates are staged, so a return to it finds its entry.
pub const ENTRY: &str = "anima-current.conf";
const LOADER: &str = "EFI/BOOT/BOOTX64.EFI";
const SECOND_LOADER: &str = "EFI/systemd/systemd-bootx64.efi";

enum Content {
    File(PathBuf),
    Text(String),
}

/// The system to copy, and what its loader reads.
pub struct Start<'a> {
    pub system: &'a Path,
    /// The name of its kernel folder.
    pub hash: &'a str,
    pub entry: String,
    pub menu: String,
}

pub struct Plan {
    hash: String,
    /// In the order of writing. A cut at any point leaves a partition that starts the old system,
    /// starts the new one, or has no loader yet.
    files: Vec<(PathBuf, Content)>,
}

impl Plan {
    /// `boot` is the partition whose loader started the computer.
    pub fn new(boot: &Path, start: Start) -> Result<Self> {
        let Start {
            system,
            hash,
            entry,
            menu,
        } = start;
        let assets = Path::new("EFI/anima").join(hash);
        let mut files = vec![
            (assets.join("kernel"), Content::File(system.join("kernel"))),
            (assets.join("initrd"), Content::File(system.join("initrd"))),
            (
                Path::new("loader/entries").join(ENTRY),
                Content::Text(entry),
            ),
            ("loader/loader.conf".into(), Content::Text(menu)),
        ];
        if boot.join(SECOND_LOADER).try_exists()? {
            files.push((
                SECOND_LOADER.into(),
                Content::File(boot.join(SECOND_LOADER)),
            ));
        }
        files.push((LOADER.into(), Content::File(boot.join(LOADER))));
        Ok(Self {
            hash: hash.to_owned(),
            files,
        })
    }

    /// Make the partition at `target` start this system and no other. Returns whether it changed.
    pub fn write(&self, target: &Path) -> Result<bool> {
        let mut changed = false;
        for (path, content) in &self.files {
            let bytes = match content {
                Content::File(source) => fs::read(source)?,
                Content::Text(text) => text.clone().into_bytes(),
            };
            let path = target.join(path);
            if holds(&path, &bytes)? {
                continue;
            }
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder)?;
            }
            state::atomic(&path, &bytes)?;
            changed = true;
        }
        Ok(self.remove_others(target)? || changed)
    }

    /// An entry left here could start a trial, or a system that the store no longer has.
    fn remove_others(&self, target: &Path) -> Result<bool> {
        let mut changed = false;
        for entry in listed(&target.join("loader/entries"))? {
            if entry.file_name().is_some_and(|name| name != ENTRY) {
                fs::remove_file(entry)?;
                changed = true;
            }
        }
        for folder in listed(&target.join("EFI/anima"))? {
            if folder
                .file_name()
                .is_some_and(|name| name != self.hash.as_str())
            {
                fs::remove_dir_all(folder)?;
                changed = true;
            }
        }
        // The kernels of the installer's own entries, which are gone now.
        let installed = target.join("EFI/nixos");
        if installed.try_exists()? {
            fs::remove_dir_all(installed)?;
            changed = true;
        }
        Ok(changed)
    }
}

/// A file that cannot be read is written again.
fn holds(path: &Path, bytes: &[u8]) -> Result<bool> {
    match fs::metadata(path) {
        Ok(found) if found.len() == bytes.len() as u64 => {
            Ok(fs::read(path).is_ok_and(|held| held == bytes))
        }
        Ok(_) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn listed(folder: &Path) -> io::Result<Vec<PathBuf>> {
    match fs::read_dir(folder) {
        Ok(entries) => entries.map(|entry| Ok(entry?.path())).collect(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}
