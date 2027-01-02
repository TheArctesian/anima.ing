//! Look inside a stored copy.
use std::{ffi::OsString, path::Path};

use super::{
    Repository, Request, Stopped, clean, done,
    report::{self, Entry, Page},
};
use crate::{
    failure::{Failure, Reason},
    thing::CopyId,
};

/// The files and links below a path, and whether nothing but those and folders is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measured {
    pub files: u64,
    pub bytes: u64,
    pub plain: bool,
}

impl Default for Measured {
    fn default() -> Self {
        Self {
            files: 0,
            bytes: 0,
            plain: true,
        }
    }
}

impl Measured {
    pub fn add(&mut self, entry: &Entry) {
        self.plain &= matches!(&*entry.kind, "file" | "dir" | "symlink");
        self.files += u64::from(matches!(&*entry.kind, "file" | "symlink"));
        if entry.kind == "file" {
            self.bytes = self.bytes.saturating_add(entry.size);
        }
    }
}

const PAGE: usize = 1000;

impl Repository<'_> {
    /// Lists one page of a folder in a copy, from the entry number `first`.
    ///
    /// # Errors
    /// The place is away, or the copy does not hold this folder.
    pub fn files(&self, (copy, folder): (&CopyId, &str), first: usize) -> Result<Page, Failure> {
        let (mut seen, mut entries) = (0, Vec::new());
        self.look((copy, folder), &mut |entry| {
            if (first..first.saturating_add(PAGE)).contains(&seen) {
                entries.push(entry);
            }
            seen += 1;
        })?;
        Ok(Page {
            entries,
            more: seen > first.saturating_add(PAGE),
        })
    }

    /// Reads the whole list below `path`, before a restore.
    ///
    /// # Errors
    /// The place is away, or the copy does not hold this path.
    pub fn measure(&self, (copy, path): (&CopyId, &str)) -> Result<Measured, Failure> {
        let mut all = Measured::default();
        self.each((copy, path), &mut |entry| all.add(&entry))?;
        Ok(all)
    }

    /// Gives each entry at `path` and below it.
    ///
    /// # Errors
    /// The place is away, or the copy does not hold this path.
    pub fn each(
        &self,
        (copy, path): (&CopyId, &str),
        on_entry: &mut dyn FnMut(Entry),
    ) -> Result<(), Failure> {
        self.list((copy, path), &["ls", "--recursive"], on_entry)
    }

    /// The contents of one file of at most `limit` bytes. Nothing of it reaches a disk, and a link
    /// is not followed, because the copy can be of a server that someone else controls.
    ///
    /// # Errors
    /// The place is away, or the copy does not hold a file of this size at the path.
    pub fn read(&self, (copy, path): (&CopyId, &str), limit: usize) -> Result<Vec<u8>, Failure> {
        const NO_FILE: Failure = Failure::refused("The copy does not hold a small file here.");
        clean(path)?;
        self.ready()?;
        let (mut bytes, mut fits) = (Vec::new(), true);
        let request = Request {
            line_limit: limit,
            ..Request::read(vec![
                "dump".into(),
                "--".into(),
                copy.to_string().into(),
                path.into(),
            ])
        };
        let ended = self.run(request, &mut |line| {
            fits &= bytes.len() + line.len() <= limit;
            if fits {
                bytes.extend_from_slice(line);
            }
        })?;
        // restic can end well before it is stopped, and then a part of the file is missing here.
        fits &= ended.stopped != Some(Stopped::TooMuchOutput);
        done(&ended, Reason::TargetAway)?;
        fits.then_some(bytes).ok_or(NO_FILE)
    }

    /// Gives each entry directly in `path`. restic succeeds with an empty answer when the copy
    /// does not hold the path, so the path itself must be in the answer.
    pub(super) fn look(
        &self,
        (copy, path): (&CopyId, &str),
        on_entry: &mut dyn FnMut(Entry),
    ) -> Result<(), Failure> {
        let wanted = Path::new(path);
        self.list((copy, path), &["ls"], &mut |entry| {
            if Path::new(&entry.path).parent() == Some(wanted) {
                on_entry(entry);
            }
        })
    }

    fn list(
        &self,
        (copy, path): (&CopyId, &str),
        command: &[&str],
        on_entry: &mut dyn FnMut(Entry),
    ) -> Result<(), Failure> {
        let wanted = clean(path)?;
        self.ready()?;
        let mut arguments: Vec<OsString> = command.iter().map(OsString::from).collect();
        arguments.extend(["--".into(), copy.to_string().into(), path.into()]);
        let mut held = wanted.parent().is_none();
        let ended = self.run(Request::read(arguments), &mut |line| {
            let Some(entry) = report::message::<Entry>(line, "node") else {
                return;
            };
            held |= Path::new(&entry.path) == wanted;
            if Path::new(&entry.path).starts_with(wanted) {
                on_entry(entry);
            }
        })?;
        done(&ended, Reason::TargetAway)?;
        held.then_some(())
            .ok_or(Failure::refused("The copy does not hold this path."))
    }
}
