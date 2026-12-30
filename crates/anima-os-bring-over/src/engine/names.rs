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
            names.text.extend_from_slice(name.to_bytes_with_nul());
            names.count += 1;
            // A hostile server can send names without end.
            if names.count > MOST {
                break;
            }
        }
        Ok(names)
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
