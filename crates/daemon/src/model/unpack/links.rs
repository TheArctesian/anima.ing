//! The symbolic links of an archive (Section 6, R-387): each becomes a copy of the archive's
//! regular file that it names, so the folder of the runtime holds no link.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::path::{Component, Path};

use daemon_core::model_work::cause::Cause;
use rustix::fs::{Mode, OFlags};

use super::{BAD_ARCHIVE, DIR_FLAGS, Kind, Writer, open_dir};

const MAX_HOPS: usize = 8;

/// The `PATH_MAX` of Linux.
const MAX_TARGET_BYTES: u64 = 4096;

impl<F: Fn() -> bool> Writer<F> {
    pub(super) fn link(&mut self, path: &str, target: &str) -> Result<(), Cause> {
        let names = self.claim(path, false)?;
        self.links.push((names, target.to_owned()));
        Ok(())
    }

    pub(super) fn finish_links(&mut self) -> Result<(), Cause> {
        let links = std::mem::take(&mut self.links);
        let targets: HashMap<String, &str> = links
            .iter()
            .map(|(names, target)| (names.join("/"), target.as_str()))
            .collect();
        for (names, _) in &links {
            let source = resolve(names, &targets, &self.files).ok_or(BAD_ARCHIVE)?;
            let mode = self.files[&source];
            let mut file = open_file(&self.root, &source).map_err(|_| BAD_ARCHIVE)?;
            self.place(names, Kind::File(mode), &mut file)?;
        }
        Ok(())
    }
}

pub(super) fn read_target(bytes: &mut dyn Read) -> Result<String, Cause> {
    let mut target = Vec::new();
    bytes
        .take(MAX_TARGET_BYTES + 1)
        .read_to_end(&mut target)
        .map_err(|_| BAD_ARCHIVE)?;
    if target.len() as u64 > MAX_TARGET_BYTES {
        return Err(BAD_ARCHIVE);
    }
    String::from_utf8(target).map_err(|_| BAD_ARCHIVE)
}

fn resolve(
    link: &[String],
    targets: &HashMap<String, &str>,
    files: &HashMap<String, u32>,
) -> Option<String> {
    let mut at = link.to_vec();
    for _ in 0..MAX_HOPS {
        at = join(&at, targets.get(&at.join("/"))?)?;
        let path = at.join("/");
        if files.contains_key(&path) {
            return Some(path);
        }
    }
    None
}

fn join(link: &[String], target: &str) -> Option<Vec<String>> {
    if target.is_empty() || target.ends_with('/') || target.contains('\\') {
        return None;
    }
    let mut names = link.get(..link.len().checked_sub(1)?)?.to_vec();
    for part in Path::new(target).components() {
        match part {
            Component::Normal(name) => names.push(name.to_str()?.to_owned()),
            Component::CurDir => {}
            Component::ParentDir => drop(names.pop()?),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    (!names.is_empty()).then_some(names)
}

/// No link is followed at any part of `path`.
fn open_file(root: &OwnedFd, path: &str) -> io::Result<File> {
    let names: Vec<&str> = path.split('/').collect();
    let (last, parents) = names.split_last().ok_or(io::ErrorKind::InvalidInput)?;
    let mut dir = rustix::fs::openat(root, ".", DIR_FLAGS, Mode::empty())?;
    for name in parents {
        dir = open_dir(&dir, name, false)?;
    }
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    Ok(File::from(rustix::fs::openat(
        &dir,
        *last,
        flags,
        Mode::empty(),
    )?))
}
