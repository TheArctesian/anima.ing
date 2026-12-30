//! The words of a path inside a folder.
use crate::{Error, Result};
use std::ffi::CString;

const LONGEST_NAME: usize = 255;
/// Names of the system itself, for work that is not complete.
pub const SYSTEM: &str = ".anima-";

/// Parts joined by "/", each a plain name. Empty at the top of the folder.
#[derive(Clone, Copy)]
pub struct FilePath<'a>(&'a str);

impl<'a> FilePath<'a> {
    pub fn parse(text: &'a str) -> Result<Self> {
        if text.is_empty() || text.split('/').all(is_name) {
            Ok(Self(text))
        } else {
            Err(Error::BadPath("The path holds a name that is not allowed."))
        }
    }

    /// The path for the kernel, which knows no empty one.
    pub fn text(self) -> &'a str {
        if self.0.is_empty() { "." } else { self.0 }
    }

    /// The directory and the last name. The top of the folder has none.
    pub fn split(self) -> Result<(Self, CString)> {
        let (parent, name) = self.0.rsplit_once('/').unwrap_or(("", self.0));
        let name = CString::new(name).ok().filter(|name| !name.is_empty());
        let name = name.ok_or(Error::BadPath("Name something inside the folder."))?;
        Ok((Self(parent), name))
    }
}

fn is_name(part: &str) -> bool {
    !["", ".", ".."].contains(&part)
        && part.len() <= LONGEST_NAME
        && !part.contains('\0')
        && !part.starts_with(SYSTEM)
}
