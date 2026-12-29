//! Look at stored copies.
use std::collections::BTreeMap;

use uuid::Uuid;

use super::{
    Backup,
    config::Chosen,
    copying::FILES,
    places::Opened,
    sources::{Source, sources},
};
use crate::{
    answer::{Copies, Copy, File, Files, Unreachable},
    failure::{Failure, Reason},
    restic::{Mark, StoredCopy},
    thing::{CopyId, Thing},
};

/// A stored copy, the open place that holds it, and the top of its files.
pub(super) struct Found<'a> {
    pub opened: Opened<'a>,
    pub stored: StoredCopy,
    pub thing: Thing,
    pub files: String,
}

impl<'b> Backup<'b> {
    /// Lists the copies of one thing or of all things, or only the newest of each, at each place
    /// that can be asked. The answer names the others.
    ///
    /// # Errors
    /// The records cannot be read.
    pub fn copies(&self, thing: Option<&Thing>, newest: bool) -> Result<Copies, Failure> {
        let mut all = Copies {
            copies: Vec::new(),
            away: Vec::new(),
            unreachable: Vec::new(),
        };
        let here = sources(&self.shared.list().unwrap_or_default())?;
        for place in &self.config()?.places {
            match self.listed(place, thing) {
                Ok((opened, stored)) => {
                    let mut found: Vec<_> = stored
                        .iter()
                        .filter_map(|copy| shown(copy, place.id))
                        .collect();
                    if newest {
                        only_newest(&mut found);
                    }
                    self.name(&mut found, &here, &opened)?;
                    all.copies.append(&mut found);
                }
                Err(failure) => {
                    if failure.reason == Reason::TargetAway {
                        all.away.push(place.id);
                    }
                    all.unreachable.push(Unreachable {
                        place: place.id,
                        reason: failure.reason,
                    });
                }
            }
        }
        if newest {
            only_newest(&mut all.copies);
        }
        all.copies.sort_by_key(|copy| std::cmp::Reverse(copy.at));
        Ok(all)
    }

    /// Opens a place and lists its copies, oldest first.
    fn listed(
        &self,
        place: &Chosen,
        thing: Option<&Thing>,
    ) -> Result<(Opened<'b>, Vec<StoredCopy>), Failure> {
        let opened = self.mounted(place)?;
        if !opened.place.password_file.exists() {
            return Err(Failure::new(
                Reason::NeedsPerson,
                "The recovery key of this place must be typed again.",
            ));
        }
        let stored = opened.repository(self.engine).copies(thing)?;
        Ok((opened, stored))
    }

    /// Names each copy as this server does now, or did when it made the copy, or as the settings
    /// beside the copy do.
    fn name(
        &self,
        copies: &mut [Copy],
        here: &[Source],
        opened: &Opened<'_>,
    ) -> Result<(), Failure> {
        let known = self.known(opened.id)?.names;
        for copy in &mut *copies {
            let now = here.iter().find(|source| source.thing == copy.thing);
            copy.name = now
                .map(|source| source.name.clone())
                .or_else(|| known.get(&copy.thing).cloned());
        }
        if copies.iter().any(|copy| copy.name.is_none())
            && let Ok(Some((settings, _))) = self.old_settings(opened)
        {
            for copy in copies.iter_mut().filter(|copy| copy.name.is_none()) {
                copy.name = settings.name_of(&copy.thing);
            }
        }
        Ok(())
    }

    /// Lists one page of a folder in a copy. `/` is the top of the files.
    ///
    /// # Errors
    /// No place that is plugged in holds the copy, or the copy does not hold the path.
    pub fn files(&self, (copy, path): (&CopyId, &str), first: usize) -> Result<Files, Failure> {
        let found = self.find(copy)?;
        let inside = inside(&found.files, path)?;
        let repository = found.opened.repository(self.engine);
        let page = repository.files((copy, &inside), first)?;
        let count = page.entries.len();
        let entries = page.entries.into_iter().map(|entry| File {
            path: outside(&found.files, &entry.path),
            name: entry.name,
            kind: entry.kind,
            bytes: entry.size,
        });
        Ok(Files {
            copy: copy.clone(),
            path: path.into(),
            entries: entries.collect(),
            next: page.more.then_some(first + count),
        })
    }

    pub(super) fn find(&self, copy: &CopyId) -> Result<Found<'b>, Failure> {
        let mut missing = None;
        for place in &self.config()?.places {
            let (opened, all) = match self.listed(place, None) {
                Ok(found) => found,
                Err(failure) => {
                    missing = missing.or(Some(failure));
                    continue;
                }
            };
            let Some(stored) = all.into_iter().find(|stored| stored.copy == *copy) else {
                continue;
            };
            let (Some(thing), Some(files)) = (thing_of(&stored), top_of(&stored)) else {
                return Err(Failure::refused("Another program made this copy."));
            };
            return Ok(Found {
                opened,
                stored,
                thing,
                files,
            });
        }
        // The copy can be at a place that could not be asked.
        Err(missing.unwrap_or(Failure::refused("This copy does not exist.")))
    }
}

fn only_newest(copies: &mut Vec<Copy>) {
    let mut newest: BTreeMap<Thing, Copy> = BTreeMap::new();
    for copy in copies.drain(..) {
        if newest
            .get(&copy.thing)
            .is_none_or(|known| known.at < copy.at)
        {
            newest.insert(copy.thing.clone(), copy);
        }
    }
    copies.extend(newest.into_values());
}

pub(super) fn has(copy: &StoredCopy, mark: Mark) -> bool {
    copy.tags.iter().any(|tag| tag == mark.tag())
}

pub(super) fn thing_of(copy: &StoredCopy) -> Option<Thing> {
    copy.tags.iter().find_map(|tag| tag.parse().ok())
}

/// The server that made the copy chose the path, so the copy itself says where its files are.
pub(super) fn top_of(copy: &StoredCopy) -> Option<String> {
    let end = format!("/{FILES}");
    copy.paths.iter().find(|path| path.ends_with(&end)).cloned()
}

fn shown(copy: &StoredCopy, place: Uuid) -> Option<Copy> {
    Some(Copy {
        copy: copy.copy.clone(),
        place,
        thing: thing_of(copy)?,
        name: None,
        at: copy.at.timestamp(),
        files: copy.files,
        bytes: copy.bytes,
        complete: has(copy, Mark::Complete),
        asked: has(copy, Mark::Asked),
        kept: has(copy, Mark::Keep),
    })
}

/// The path in the copy of a path that a person sees.
pub(super) fn inside(top: &str, path: &str) -> Result<String, Failure> {
    let plain = path.starts_with('/') && !path.split('/').any(|part| matches!(part, "." | ".."));
    if !plain {
        return Err(Failure::refused("The path in the copy is not valid."));
    }
    Ok(format!("{top}{path}").trim_end_matches('/').to_owned())
}

fn outside(top: &str, path: &str) -> String {
    path.strip_prefix(top).unwrap_or(path).to_owned()
}
