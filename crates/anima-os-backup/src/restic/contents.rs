//! Look inside a stored copy.
use std::path::Path;

use super::{Repository, Request, clean, done};
use crate::{
    failure::{Failure, Reason},
    report::{self, Entry, Page},
    thing::CopyId,
};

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

    /// Gives each entry directly in `path`. restic succeeds with an empty answer when the copy
    /// does not hold the path, so the path itself must be in the answer.
    pub(super) fn look(
        &self,
        (copy, path): (&CopyId, &str),
        on_entry: &mut dyn FnMut(Entry),
    ) -> Result<(), Failure> {
        let wanted = clean(path)?;
        self.ready()?;
        let arguments = vec![
            "ls".into(),
            "--".into(),
            copy.to_string().into(),
            path.into(),
        ];
        let mut held = wanted.parent().is_none();
        let ended = self.run(Request::short(arguments), &mut |line| {
            let Some(entry) = report::message::<Entry>(line, "node") else {
                return;
            };
            held |= Path::new(&entry.path) == wanted;
            if Path::new(&entry.path).parent() == Some(wanted) {
                on_entry(entry);
            }
        })?;
        done(&ended, Reason::TargetAway)?;
        held.then_some(())
            .ok_or(Failure::refused("The copy does not hold this path."))
    }
}
