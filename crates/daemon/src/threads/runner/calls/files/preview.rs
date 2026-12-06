//! A bounded, descriptor-rooted text read for the desktop Files panel.

use std::io::Read as _;
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Component, Path};

use agent_threads::files::{FilePreview, Ignored, left_out};
use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags, fstat, open, openat, statat};
use serde::{Deserialize, Serialize};

use crate::threads::git::run::folder::FolderId;

use super::{DEEPEST, MAX_IGNORE_FILE, MOST_WALKED, opened};

const MAX_PATH_BYTES: usize = 4096;
const MAX_TEXT_BYTES: usize = 64 * 1024;
const MAX_LINES: usize = 2000;

/// The directory chosen for a local start. A replaced directory cannot inherit its access.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::threads::runner) struct PreviewRoot {
    device: u64,
    inode: u64,
}

impl PreviewRoot {
    pub(in crate::threads::runner) fn find(folder: &Path) -> Option<Self> {
        Self::from_file(&std::fs::File::from(root(folder)?))
    }

    pub(in crate::threads::runner) fn registered(identity: FolderId) -> Self {
        let (device, inode) = identity.coordinates();
        Self { device, inode }
    }

    pub(super) fn pinned(self, folder: &Path) -> Option<OwnedFd> {
        let here = std::fs::File::from(root(folder)?);
        (Self::from_file(&here)? == self).then(|| OwnedFd::from(here))
    }

    fn from_file(folder: &std::fs::File) -> Option<Self> {
        let stat = folder.metadata().ok()?;
        Some(Self {
            device: stat.dev(),
            inode: stat.ino(),
        })
    }

    pub(super) fn read(self, folder: &Path, path: &str) -> FilePreview {
        let Some(file) = self.file(folder, path) else {
            return FilePreview::Unavailable;
        };
        text(file)
    }

    fn file(self, folder: &Path, path: &str) -> Option<std::fs::File> {
        let parts = path_parts(path)?;
        let (name, folders) = parts.split_last()?;
        let mut here = self.pinned(folder)?;
        let mut ignored = Ignored::default().with("", &root_exclude(&here)?);
        let mut base = String::new();
        for part in folders {
            ignored = ignored.with(&base, &rules(&here, ".gitignore")?);
            if !base.is_empty() {
                base.push('/');
            }
            base.push_str(part);
            if hidden(&ignored, &base, true) || !named(&here, part) {
                return None;
            }
            here = openat(here, *part, opened(true), Mode::empty()).ok()?;
        }
        ignored = ignored.with(&base, &rules(&here, ".gitignore")?);
        if hidden(&ignored, path, false) || !named(&here, name) {
            return None;
        }
        regular(&here, name)
    }
}

fn path_parts(path: &str) -> Option<Vec<&str>> {
    if path.len() > MAX_PATH_BYTES || path.contains('\\') || path.chars().any(char::is_control) {
        return None;
    }
    let parts: Vec<_> = path.split('/').collect();
    (parts.len() <= DEEPEST + 1 && !parts.iter().any(|part| matches!(*part, "" | "." | "..")))
        .then_some(parts)
}

/// Resolve the stored absolute path one component at a time, from a known root descriptor.
fn root(folder: &Path) -> Option<OwnedFd> {
    let mut parts = folder.components();
    if parts.next() != Some(Component::RootDir) {
        return None;
    }
    let mut fd = open("/", opened(true), Mode::empty()).ok()?;
    for part in parts {
        let Component::Normal(name) = part else {
            return None;
        };
        fd = openat(fd, name, opened(true), Mode::empty()).ok()?;
    }
    Some(fd)
}

fn hidden(ignored: &Ignored, path: &str, folder: bool) -> bool {
    path.rsplit('/')
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case(".git"))
        || left_out(path, folder)
        || ignored.leaves_out(path, folder)
}

// An exact directory entry prevents an alias on a case-insensitive filesystem from
// evading the ignore or secret-name policy applied to the listed path.
fn named(folder: &OwnedFd, name: &str) -> bool {
    Dir::read_from(folder).is_ok_and(|entries| {
        entries
            .take(MOST_WALKED)
            .flatten()
            .any(|entry| entry.file_name().to_bytes() == name.as_bytes())
    })
}

fn root_exclude(folder: &OwnedFd) -> Option<String> {
    let stat = match statat(folder, ".git", AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => stat,
        Err(rustix::io::Errno::NOENT) => return Some(String::new()),
        Err(_) => return None,
    };
    match FileType::from_raw_mode(stat.st_mode) {
        // A linked worktree's metadata is outside the workspace read boundary.
        FileType::RegularFile => Some(String::new()),
        FileType::Directory => {
            let git = openat(folder, ".git", opened(true), Mode::empty()).ok()?;
            match openat(git, "info", opened(true), Mode::empty()) {
                Ok(info) => rules(&info, "exclude"),
                Err(rustix::io::Errno::NOENT) => Some(String::new()),
                Err(_) => None,
            }
        }
        _ => None,
    }
}

fn rules(folder: &OwnedFd, name: &str) -> Option<String> {
    match statat(folder, name, AtFlags::SYMLINK_NOFOLLOW) {
        Err(rustix::io::Errno::NOENT) => return Some(String::new()),
        Ok(stat) if FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile => {}
        _ => return None,
    }
    let file = regular(folder, name)?;
    let mut bytes = Vec::new();
    file.take(MAX_IGNORE_FILE + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= MAX_IGNORE_FILE)
        .then(|| String::from_utf8(bytes).ok())
        .flatten()
}

fn regular(folder: &OwnedFd, name: &str) -> Option<std::fs::File> {
    let flags = opened(false) | OFlags::NONBLOCK | OFlags::NOCTTY;
    let named = statat(folder, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;
    if FileType::from_raw_mode(named.st_mode) != FileType::RegularFile {
        return None;
    }
    let fd = openat(folder, name, flags, Mode::empty()).ok()?;
    let stat = fstat(&fd).ok()?;
    (FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile
        && stat.st_nlink == 1
        && named.st_dev == stat.st_dev
        && named.st_ino == stat.st_ino)
        .then(|| std::fs::File::from(fd))
}

fn text(file: std::fs::File) -> FilePreview {
    let mut bytes = Vec::new();
    if file
        .take((MAX_TEXT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return FilePreview::Unavailable;
    }
    let mut truncated = bytes.len() > MAX_TEXT_BYTES;
    bytes.truncate(MAX_TEXT_BYTES);
    if let Some(limit) = bytes
        .iter()
        .enumerate()
        .filter(|(_, byte)| **byte == b'\n')
        .nth(MAX_LINES - 1)
        .map(|(offset, _)| offset + 1)
        && limit < bytes.len()
    {
        bytes.truncate(limit);
        truncated = true;
    }
    let preview = match std::str::from_utf8(&bytes) {
        Ok(preview) => preview,
        Err(error) if truncated && error.error_len().is_none() => {
            let Ok(preview) = std::str::from_utf8(&bytes[..error.valid_up_to()]) else {
                return FilePreview::NotText;
            };
            preview
        }
        Err(_) => return FilePreview::NotText,
    };
    if preview
        .chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
    {
        return FilePreview::NotText;
    }
    FilePreview::Text {
        text: preview.to_owned(),
        truncated,
    }
}
