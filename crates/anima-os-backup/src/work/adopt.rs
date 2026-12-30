//! Open the copies of an earlier server with the recovery key, and nothing else of it. The copies
//! stay unchanged until a person confirms that the earlier server is off.
use std::collections::BTreeMap;

use uuid::Uuid;

use super::{
    Backup,
    browse::{has, thing_of},
    config::{Chosen, Config},
    places::{Opened, require_name, stores},
    recovery::{normal, write_password, write_secret},
};
use crate::{
    answer::{Access, Adopted, AdoptedThing, OnePlace, ServerName},
    durable,
    failure::{Failure, Reason},
    restic::{KeyOf, Mark, StoredCopy},
    thing::Thing,
};

/// The drive with the copies, and the recovery key of the earlier server.
#[derive(Clone)]
pub struct AdoptAsk {
    pub file_system: String,
    pub name: Option<String>,
    pub recovery_key: String,
}

impl Backup<'_> {
    /// Opens the copies on a drive for reading only, and says what they hold. After a restart of
    /// the server the key must be typed again, because it is never stored.
    ///
    /// # Errors
    /// The drive is away or holds no copies, or the key does not open them.
    pub fn adopt(&self, ask: &AdoptAsk) -> Result<Adopted, Failure> {
        let key = normal(&ask.recovery_key)?;
        let _lock = self.lock()?;
        let mut config = self.config()?;
        let place = self.old_place(ask, &mut config)?;
        let (opened, folder, used) = self.with_key((&place, &key))?;
        let place = Chosen {
            folder,
            key_checked_at: Some(self.now()),
            key_checked: Some(used),
            ..place
        };
        config.places.retain(|known| known.id != place.id);
        config.places.push(place.clone());
        config.write(&self.paths.config())?;
        self.compare_keys(&opened)?;
        self.answered(&opened)?;
        self.trouble(place.id, None)?;
        self.preview(&opened)
    }

    /// Lets this server write to the copies of the earlier one, which is off for good.
    ///
    /// # Errors
    /// The place is away, or its recovery key must be typed again first.
    pub fn take_over(&self, id: Uuid) -> Result<OnePlace, Failure> {
        let _lock = self.lock()?;
        let mut config = self.config()?;
        let place = config.place(id)?.clone();
        if place.access == Access::ReadWrite {
            return Err(Failure::refused(
                "This server writes to this place already.",
            ));
        }
        let writes = Chosen {
            access: Access::ReadWrite,
            ..place
        };
        let mut opened = self.mounted(&writes)?;
        let typed = self.paths.typed_key(id);
        let password = self.paths.password(id);
        opened.place.password_file.clone_from(&typed);
        write_password(&password)?;
        let server = self.server_name();
        let repository = opened.repository(self.engine);
        repository.add_key(&password, (KeyOf::Server, &server))?;
        opened.place.password_file = password;
        opened.repository(self.engine).keys()?;
        let known = config.place_mut(id)?;
        known.access = Access::ReadWrite;
        // The first cleanup is a month from now.
        known.added_at = self.now();
        config.write(&self.paths.config())?;
        super::places::absent(&typed)?;
        self.dated_now(id)?;
        self.one(id)
    }

    /// The read-only place for a drive: the one of an earlier `adopt`, or a new one.
    fn old_place(&self, ask: &AdoptAsk, config: &mut Config) -> Result<Chosen, Failure> {
        let same = |place: &&Chosen| {
            place.file_system == ask.file_system && place.access == Access::ReadOnly
        };
        if let Some(known) = config.places.iter().find(same) {
            return Ok(known.clone());
        }
        let drive = self.free_drive(&ask.file_system, config)?;
        let name = ask.name.clone().unwrap_or_else(|| "Earlier server".into());
        require_name(&name)?;
        let now = self.now();
        Ok(Chosen {
            id: Uuid::now_v7(),
            name,
            file_system: ask.file_system.clone(),
            model: drive.model,
            size_bytes: Some(drive.size_bytes),
            folder: String::new(),
            access: Access::ReadOnly,
            added_at: now,
            key_made_at: Some(now),
            key_checked_at: None,
            key_checked: None,
            key_pending: None,
        })
    }

    /// Finds the store on the drive that the key opens, its folder, and the name that restic gives
    /// to the key. A drive can hold the stores of many servers.
    fn with_key(
        &self,
        (place, key): (&Chosen, &str),
    ) -> Result<(Opened<'_>, String, String), Failure> {
        let typed = self.paths.typed_key(place.id);
        durable::folder(typed.parent().unwrap_or(&typed))?;
        let first = self.mounted(place)?;
        let all = stores(first.top());
        drop(first);
        if all.is_empty() {
            return Err(Failure::new(
                Reason::NeedsPerson,
                "This drive holds no copies of an Anima OS server.",
            ));
        }
        for folder in all {
            let tried = Chosen {
                folder: folder.clone(),
                ..place.clone()
            };
            let opened = self.mounted(&tried)?;
            let file = self.typed(key)?;
            match self.key_in(&opened, &file.0) {
                Ok(used) => {
                    write_secret(&typed, key)?;
                    return Ok((opened, folder, used));
                }
                Err(failure) if failure.reason == Reason::KeyRefused => {}
                Err(failure) => return Err(failure),
            }
        }
        Err(Reason::KeyRefused.into())
    }

    fn preview(&self, opened: &Opened<'_>) -> Result<Adopted, Failure> {
        let copies = opened.repository(self.engine).copies(None)?;
        // The rest is of use without the names too.
        let settings = self.old_settings(opened).ok().flatten();
        let mut things: BTreeMap<Thing, Vec<&StoredCopy>> = BTreeMap::new();
        for copy in &copies {
            if let Some(thing) = thing_of(copy) {
                things.entry(thing).or_default().push(copy);
            }
        }
        let things = things.into_iter().filter_map(|(thing, copies)| {
            let complete = copies.iter().rev().find(|copy| has(copy, Mark::Complete));
            let best = complete.or(copies.last())?;
            Some(AdoptedThing {
                name: settings.as_ref().and_then(|(old, _)| old.name_of(&thing)),
                thing,
                copies: copies.len(),
                copy: best.copy.clone(),
                at: best.at.timestamp(),
                bytes: best.bytes,
                complete: complete.is_some(),
            })
        });
        Ok(Adopted {
            things: things.collect(),
            place: self.one(opened.id)?.place,
            server: settings.map(|(old, copied_at)| ServerName {
                name: old.name,
                copied_at,
            }),
        })
    }
}
