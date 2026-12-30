//! The parts that a person left out. Each must still have its name, or what the person left out
//! would come under another one.
use std::{
    collections::{BTreeMap, BTreeSet},
    os::fd::AsFd,
};

use rustix::fs::{AtFlags, FileType, statat};

use super::names::Names;
use crate::{Error, Result, path::SourcePath};

/// What to do when a part is not at the source any more.
#[derive(Clone, Copy, Debug)]
pub enum Missing<'a> {
    /// Go on, and tell the person.
    Tell,
    /// Stop, unless the person knows of it.
    Known(&'a [SourcePath]),
}

pub struct Skips<'a> {
    parts: BTreeSet<&'a str>,
    /// Names that are not copied for a reason of this server. They may go away.
    passed: BTreeSet<&'a str>,
    /// Folder by folder, the names on the way to a part.
    expected: BTreeMap<&'a str, BTreeSet<&'a str>>,
    rule: Missing<'a>,
    pub missing: BTreeSet<SourcePath>,
}

impl<'a> Skips<'a> {
    /// `parts` are inside the folder `top`, and none is inside one of `passed`.
    #[must_use]
    pub fn new(
        top: &SourcePath,
        parts: &[&'a SourcePath],
        passed: &'a [SourcePath],
        rule: Missing<'a>,
    ) -> Self {
        let parts: BTreeSet<_> = parts.iter().map(|part| part.as_str()).collect();
        let mut expected: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for part in &parts {
            let mut rest = *part;
            while rest.len() > top.as_str().len() {
                let (above, name) = rest.rsplit_once('/').unwrap_or(("", rest));
                expected.entry(above).or_default().insert(name);
                rest = above;
            }
        }
        Self {
            parts,
            passed: passed.iter().map(SourcePath::as_str).collect(),
            expected,
            rule,
            missing: BTreeSet::new(),
        }
    }

    pub(super) fn passes_by(&self, path: &str) -> bool {
        self.parts.contains(path) || self.passed.contains(path)
    }

    /// Call this with the list of a folder before anything in it is copied.
    pub(super) fn require(&mut self, path: &str, open: impl AsFd, names: &Names) -> Result<()> {
        let Some(expected) = self.expected.get(path) else {
            return Ok(());
        };
        for name in expected {
            let below = if path.is_empty() {
                (*name).to_owned()
            } else {
                format!("{path}/{name}")
            };
            let is_part = self.parts.contains(&*below);
            let is_folder = || {
                let stat = statat(&open, *name, AtFlags::SYMLINK_NOFOLLOW);
                // One that cannot be read is found by the walk.
                stat.map_or(true, |stat| {
                    FileType::from_raw_mode(stat.st_mode) == FileType::Directory
                })
            };
            if names.has(name) && (is_part || is_folder()) {
                continue;
            }
            let inside = |part: &&&str| {
                let rest = part.strip_prefix(&*below);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            };
            for part in self.parts.iter().filter(inside) {
                let part = SourcePath::try_from((*part).to_owned())?;
                if let Missing::Known(known) = self.rule
                    && !known.contains(&part)
                {
                    return Err(Error::PartGone);
                }
                self.missing.insert(part);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};

    use super::*;

    /// A server opens "Private" for "private", but its list has the true name.
    #[test]
    fn the_list_decides_and_not_what_the_server_opens() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["opens/private", "lists/Private"] {
            fs::create_dir_all(folder.path().join(name)).unwrap();
        }
        let open = |name: &str| File::open(folder.path().join(name)).unwrap();
        let path = |text: &str| SourcePath::try_from(text.to_owned()).unwrap();
        let (top, part) = (path("share"), path("share/private"));
        let require = |listed: &str| {
            let mut skips = Skips::new(&top, &[&part], &[], Missing::Known(&[]));
            let names = Names::of(open(listed)).unwrap();
            skips.require("share", open("opens"), &names)
        };
        assert_eq!(require("opens"), Ok(()));
        assert_eq!(require("lists"), Err(Error::PartGone));
    }
}
