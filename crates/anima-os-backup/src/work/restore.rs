//! Bring files back, always beside the live ones: a shared folder comes back as a new shared
//! folder, and the settings of a server as files that only the administrator can read.
use std::{fs, path::Path};

use anima_os_jobs::StartedBy;
use uuid::Uuid;

use super::{
    Answered, Backup, RestoreAsk,
    browse::{Found, inside},
    host::{SharedFolder, move_contents},
    running::{Entered, Running, UNFINISHED},
    sources::{SETTINGS, Settings},
};
use crate::{
    answer::{BroughtBack, NewFolder, RestoreDone},
    durable,
    failure::{Failure, Reason},
    restic::Restored,
    thing::Thing,
};

const GIB: u64 = 1024 * 1024 * 1024;
const NAME_LIMIT: usize = 64;
/// How many restores the status can name.
const RESTORED_LIMIT: usize = 20;
/// No settings of a server are larger.
const SETTINGS_LIMIT: usize = 1024 * 1024;

impl<'b> Backup<'b> {
    /// Restores a thing, or one path of it.
    ///
    /// # Errors
    /// The copy is of another thing, there is too little space, or not everything came back. A
    /// restore that does not finish leaves nothing behind.
    pub fn restore(&self, ask: &RestoreAsk) -> Result<Answered<RestoreDone>, Failure> {
        let name = self.name_of(&ask.thing);
        let (_lock, mut running) =
            match self.enter(("backup-restore", &name), ask.job, StartedBy::Person)? {
                Entered::New(lock, running) => (lock, running),
                Entered::Same(same) => return Ok(Answered::Same(same)),
            };
        let done = self.find(&ask.copy).and_then(|found| {
            self.bring_back((&found, ask), &mut running, &name)
                .map_err(|failure| self.or_away(&found.opened, failure))
        });
        running.end(
            done.as_ref().err().map(|failure| failure.reason),
            self.now(),
        )?;
        let done = done?;
        self.keep_restored(&done)?;
        Ok(Answered::Done(done))
    }

    /// The caller holds the lock.
    fn keep_restored(&self, done: &RestoreDone) -> Result<(), Failure> {
        let mut state = self.state()?;
        state.restored.insert(
            0,
            BroughtBack {
                job: done.job,
                thing: done.thing.clone(),
                folder: done.folder.as_ref().map(|folder| folder.id),
                name: done.folder.as_ref().map(|folder| folder.name.clone()),
                path: done.path.clone(),
                at: self.now(),
            },
        );
        state.restored.truncate(RESTORED_LIMIT);
        state.write(&self.paths.record())
    }

    fn bring_back(
        &self,
        (found, ask): (&Found<'b>, &RestoreAsk),
        running: &mut Running,
        name: &str,
    ) -> Result<RestoreDone, Failure> {
        if found.thing != ask.thing {
            return Err(Failure::refused("This copy is of another thing."));
        }
        let path = inside(&found.files, ask.path.as_deref().unwrap_or("/"))?;
        let repository = found.opened.repository(self.engine);
        running.step("checking", self.now())?;
        let measured = repository.measure((&ask.copy, &path))?;
        if !measured.plain {
            return Err(Failure::refused(
                "The copy holds something that is not a file, a folder or a link.",
            ));
        }
        self.room_for(measured.bytes)?;
        let (place, folder) = if ask.thing.folder().is_some() {
            let limit = measured.bytes.saturating_add(measured.bytes / 10).max(GIB);
            let folder = self.new_folder(name, limit)?;
            (folder.path.clone(), Some(folder))
        } else {
            let place = self.paths.restores().join(running.id().to_string());
            (place, None)
        };
        let restored = self.fill((found, &path), running, &place);
        if restored.is_err() {
            // What stays now goes away at the next start.
            let _ = self.recover_now_files(folder.as_ref());
        }
        let restored = restored?;
        if let Some(folder) = &folder {
            self.left_behind(|left| {
                left.folders.remove(&folder.id);
            })?;
        }
        Ok(RestoreDone {
            job: running.id(),
            copy: ask.copy.clone(),
            thing: ask.thing.clone(),
            files: restored.files,
            bytes: restored.bytes,
            path: place,
            folder: folder.map(|folder| NewFolder {
                id: folder.id,
                name: folder.name,
            }),
        })
    }

    /// Restores into a private folder first, so that nobody sees a half of it.
    fn fill(
        &self,
        (found, path): (&Found<'b>, &str),
        running: &mut Running,
        place: &Path,
    ) -> Result<Restored, Failure> {
        const FAILED: Failure = Failure::internal("The restored files could not be moved.");
        running.step("restoring", self.now())?;
        durable::folder(&self.paths.restores())?;
        let beside = if place.is_dir() {
            // Beside the names that a person chose, so it must not be one of them.
            place.join(format!(".{}{UNFINISHED}", Uuid::now_v7()))
        } else {
            place.with_extension(&UNFINISHED[1..])
        };
        let restored = self.watched(running, |running, stop| {
            let repository = self.engine.at(&found.opened.place, stop);
            repository.restore((&found.stored.copy, path), &beside, &mut |step| {
                running.show(step);
            })
        })?;
        let whole = path == found.files;
        let from = if whole {
            beside.join(super::copying::FILES)
        } else {
            beside.clone()
        };
        if place.is_dir() {
            move_contents(&from, place).map_err(|_| FAILED)?;
        } else {
            fs::rename(&from, place).map_err(|_| FAILED)?;
        }
        if whole {
            fs::remove_dir(&beside).map_err(|_| FAILED)?;
        }
        Ok(restored)
    }

    fn recover_now_files(&self, folder: Option<&SharedFolder>) -> Result<(), Failure> {
        let Some(folder) = folder else {
            return Ok(());
        };
        self.shared.erase(folder.id)?;
        self.left_behind(|left| {
            left.folders.remove(&folder.id);
        })
    }

    /// Makes the new shared folder under a name that is free.
    fn new_folder(&self, name: &str, limit: u64) -> Result<SharedFolder, Failure> {
        let day = (self.clock)().now.format("%Y-%m-%d");
        for count in 1..100 {
            let end = match count {
                1 => format!(" (restored {day})"),
                _ => format!(" (restored {day} {count})"),
            };
            let start: String = name.chars().take(NAME_LIMIT - end.len()).collect();
            match self.shared.create(&format!("{}{end}", start.trim()), limit) {
                Err(failure) if failure.reason == Reason::BadRequest => {}
                made => {
                    let made = made?;
                    self.left_behind(|left| {
                        left.folders.insert(made.id);
                    })?;
                    return Ok(made);
                }
            }
        }
        Err(Failure::refused("No name is free for the restored folder."))
    }

    /// The name of a thing that this server holds, or that a copy of an earlier server names.
    fn name_of(&self, thing: &Thing) -> String {
        if let Ok(source) = self.source_of(thing) {
            return source.name;
        }
        let state = self.state().unwrap_or_default();
        if let Some(name) = state
            .places
            .values()
            .find_map(|known| known.names.get(thing))
        {
            return name.clone();
        }
        let config = self.config().unwrap_or_default();
        config
            .places
            .iter()
            .filter_map(|place| self.mounted(place).ok())
            .filter_map(|opened| self.old_settings(&opened).ok().flatten())
            .find_map(|(settings, _)| settings.name_of(thing))
            .unwrap_or_else(|| "Shared folder".into())
    }

    /// The newest settings of a server at a place, and the time of that copy.
    pub(super) fn old_settings(
        &self,
        opened: &super::places::Opened<'_>,
    ) -> Result<Option<(Settings, i64)>, Failure> {
        let repository = opened.repository(self.engine);
        let copies = repository.copies(Some(&"server".parse()?))?;
        let Some((newest, top)) = copies
            .iter()
            .rev()
            .find_map(|copy| Some((copy, super::browse::top_of(copy)?)))
        else {
            return Ok(None);
        };
        let path = format!("{top}/{SETTINGS}");
        let bytes = repository.read((&newest.copy, &path), SETTINGS_LIMIT)?;
        let settings: Option<Settings> = serde_json::from_slice(&bytes).ok();
        Ok(settings.map(|settings| (settings, newest.at.timestamp())))
    }
}

impl Settings {
    pub(super) fn name_of(&self, thing: &Thing) -> Option<String> {
        if thing.folder().is_none() {
            return Some("Server settings".into());
        }
        let own = |id: Uuid| thing.folder() == Some(&id.to_string());
        let folder = self.folders.iter().find(|folder| own(folder.id))?;
        Some(folder.name.clone())
    }
}
