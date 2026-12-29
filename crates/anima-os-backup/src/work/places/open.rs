//! Mount the drive of a place for as long as the work needs it.
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use chrono::DateTime;
use uuid::Uuid;

use super::super::{Backup, Host, config::Chosen};
use crate::{
    answer::Access,
    durable,
    failure::{Failure, Reason},
    place::{Drive, DriveId, Location, Place},
    restic::{Engine, Repository},
};

/// The folder on a drive that holds one store of copies for each server.
pub(in crate::work) const COPIES: &str = "anima-backup";
static NEVER: AtomicBool = AtomicBool::new(false);

/// A mounted place. The drive is free again when this goes away.
pub(in crate::work) struct Opened<'a> {
    host: &'a dyn Host,
    mounted: PathBuf,
    pub id: Uuid,
    pub place: Place,
}

impl Opened<'_> {
    pub fn repository<'a>(&'a self, engine: &'a Engine) -> Repository<'a> {
        engine.at(&self.place, &NEVER)
    }

    /// The top of the drive.
    pub fn top(&self) -> &Path {
        &self.mounted
    }
}

impl Drop for Opened<'_> {
    fn drop(&mut self) {
        // The mount also goes away with the program.
        let _ = self.host.unmount(&self.mounted);
    }
}

impl<'b> Backup<'b> {
    /// Opens a place that must hold copies already.
    pub(in crate::work) fn open(&self, place: &Chosen) -> Result<Opened<'b>, Failure> {
        let opened = self.mounted(place)?;
        self.answered(&opened)?;
        if let Location::Folder { folder, .. } = &opened.place.location
            && !folder.join("config").is_file()
        {
            self.trouble(place.id, Some(Reason::NeedsPerson))?;
            return Err(Reason::NeedsPerson.into());
        }
        Ok(opened)
    }

    /// Opens a drive that does not hold the store of this place yet.
    pub(in crate::work) fn open_new(&self, place: &Chosen) -> Result<Opened<'b>, Failure> {
        let opened = self.mounted(place)?;
        match fs::create_dir(opened.mounted.join(COPIES)) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => {
                Err(Failure::refused("The server cannot write to this drive."))
            }
            _ => Ok(opened),
        }
    }

    pub(in crate::work) fn mounted(&self, place: &Chosen) -> Result<Opened<'b>, Failure> {
        let at = self.paths.mount(place.id);
        durable::folder(&at)?;
        self.host.mount(&place.file_system, &at, place.access)?;
        let read_only = place.access == Access::ReadOnly;
        let key = if read_only {
            self.paths.typed_key(place.id)
        } else {
            self.paths.password(place.id)
        };
        // From here the drop of `opened` unmounts the drive.
        let opened = Opened {
            host: self.host,
            id: place.id,
            place: Place {
                location: Location::Folder {
                    folder: at.join(COPIES).join(&place.folder),
                    drive: Drive::Named(DriveId::FileSystem(place.file_system.clone())),
                },
                password_file: key,
                read_only,
            },
            mounted: at,
        };
        // Refuses the disk of the system too, whatever the list of drives said.
        if self.engine.drive(&opened.mounted)? != DriveId::FileSystem(place.file_system.clone()) {
            return Err(Reason::TargetAway.into());
        }
        Ok(opened)
    }

    /// The failure of work at this place, or that its drive went away in the middle.
    pub(in crate::work) fn or_away(&self, opened: &Opened<'_>, failure: Failure) -> Failure {
        let away = self
            .config()
            .and_then(|config| Ok(config.place(opened.id)?.file_system.clone()))
            .is_ok_and(|file_system| !self.host.present(&file_system));
        if away && failure.reason != Reason::Cancelled {
            Reason::TargetAway.into()
        } else {
            failure
        }
    }

    /// Records that the drive is here, and its free space.
    pub(in crate::work) fn answered(&self, opened: &Opened<'_>) -> Result<(), Failure> {
        let free = self.host.space(&opened.mounted)?.free;
        let now = DateTime::from_timestamp(self.now(), 0);
        self.remember(opened.id, |known| {
            known.seen = now;
            known.free_bytes = Some(free);
        })
    }

    /// Records whether a person must look at the place.
    pub(in crate::work) fn trouble(
        &self,
        place: Uuid,
        reason: Option<Reason>,
    ) -> Result<(), Failure> {
        let trouble =
            reason.filter(|reason| matches!(reason, Reason::NeedsPerson | Reason::KeyRefused));
        self.remember(place, |known| known.trouble = trouble)
    }

    /// The free space of a drive that is no place, and whether it holds copies.
    pub(super) fn peek(&self, file_system: &str) -> Result<(u64, bool), Failure> {
        let at = self.paths.volatile.join("look");
        durable::folder(&at)?;
        self.host.mount(file_system, &at, Access::ReadOnly)?;
        let free = self.host.space(&at).map(|space| space.free);
        let copies = !stores(&at).is_empty();
        self.host.unmount(&at)?;
        Ok((free?, copies))
    }
}

/// The names of the stores of copies on a drive.
pub(in crate::work) fn stores(drive: &Path) -> Vec<String> {
    let folders = fs::read_dir(drive.join(COPIES)).into_iter().flatten();
    let mut names: Vec<_> = folders
        .filter_map(Result::ok)
        .filter(|folder| folder.path().join("config").is_file())
        .filter_map(|folder| folder.file_name().into_string().ok())
        .filter(|name| Uuid::try_parse(name).is_ok())
        .collect();
    names.sort();
    names
}
