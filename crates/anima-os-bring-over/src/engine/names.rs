//! The names in one folder, read as a whole. So a list that breaks off can be read again, and it is
//! known what is there before the first file is copied.
use std::{
    ffi::{CStr, CString},
    os::fd::AsFd,
};

use rustix::fs::Dir;

use crate::{Error, Result};

/// More names than one job can bring.
const MOST: usize = 5_000_000;

/// All names one after the other, because millions of single ones need much more memory.
pub struct Names {
    text: Vec<u8>,
    at: usize,
    count: usize,
}

impl Names {
    /// # Errors
    /// The list breaks off.
    pub fn of(open: impl AsFd) -> rustix::io::Result<Self> {
        let mut names = Self {
            text: Vec::new(),
            at: 0,
            count: 0,
        };
        for entry in Dir::read_from(open)? {
            let entry = entry?;
            let name = entry.file_name();
            if [c".", c".."].contains(&name) {
                continue;
            }
            names.add(name);
            // A hostile server can send names without end.
            if names.count > MOST {
                break;
            }
        }
        Ok(names.once())
    }

    fn add(&mut self, name: &CStr) {
        self.text.extend_from_slice(name.to_bytes_with_nul());
        self.count += 1;
    }

    /// A server can give a name twice. The same file must not count twice.
    fn once(self) -> Self {
        let name = |start: usize| CStr::from_bytes_until_nul(self.text.get(start..)?).ok();
        let (mut starts, mut at) = (Vec::with_capacity(self.count), 0);
        while let Some(found) = name(at) {
            starts.push(at);
            at += found.to_bytes_with_nul().len();
        }
        starts.sort_unstable_by_key(|start| name(*start));
        starts.dedup_by_key(|start| name(*start));
        if starts.len() == self.count {
            return self;
        }
        let mut names = Self {
            text: Vec::with_capacity(self.text.len()),
            at: 0,
            count: 0,
        };
        for name in starts.into_iter().filter_map(name) {
            names.add(name);
        }
        names
    }

    /// # Errors
    /// The folder has more names than one job can bring.
    pub fn require_few(&self) -> Result<()> {
        if self.count > MOST {
            return Err(Error::TooMany("One folder has too many files."));
        }
        Ok(())
    }

    /// Whether the list has exactly this name. A server may open "Private" for "private".
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.text
            .split(|byte| *byte == 0)
            .any(|other| other == name.as_bytes())
    }

    /// The name after the last one that was given.
    pub fn following(&mut self) -> Option<CString> {
        let name = CStr::from_bytes_until_nul(self.text.get(self.at..)?).ok()?;
        self.at += name.to_bytes_with_nul().len();
        Some(name.to_owned())
    }

    pub fn each(mut self) -> impl Iterator<Item = CString> {
        std::iter::from_fn(move || self.following())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_comes_twice_counts_once() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["b", "a", "ab"] {
            std::fs::write(folder.path().join(name), "x").unwrap();
        }
        let mut names = Names::of(std::fs::File::open(folder.path()).unwrap()).unwrap();
        assert_eq!(names.count, 3);
        for name in [c"a", c"ab", c"a"] {
            names.add(name);
        }
        let names = names.once();
        assert_eq!(names.count, 3);
        assert!(names.each().eq([c"a", c"ab", c"b"].map(CStr::to_owned)));
    }
}
