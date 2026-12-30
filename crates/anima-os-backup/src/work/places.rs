//! Choose a USB drive as a place, look at it, and forget it. Nothing here formats a drive or
//! deletes a copy.
mod again;
mod open;
mod view;

use std::{fs, path::Path};

use uuid::Uuid;

use super::{
    Backup, FoundDrive,
    config::{Chosen, Config},
    recovery,
};
use crate::{
    answer::{Access, Candidate, OnePlace, Places, Problem},
    durable,
    failure::{Failure, Reason},
};
pub(super) use open::{Opened, stores};
pub(super) use view::{MONTH, cleanup, cleanup_due, key_is_changed, next_test};

const NAME_LIMIT: usize = 64;

impl Backup<'_> {
    /// Lists the places and the drives that could become one.
    ///
    /// # Errors
    /// The records or the list of drives cannot be read.
    pub fn places(&self) -> Result<Places, Failure> {
        let config = self.config()?;
        // To look at a drive for its free space must not disturb a copy.
        let lock = self.lock().ok();
        let candidates = self
            .host
            .drives()?
            .into_iter()
            .map(|drive| self.candidate(drive, &config, lock.is_some()))
            .collect();
        let state = self.state()?;
        Ok(Places {
            places: config
                .places
                .iter()
                .map(|place| self.view(place, &state))
                .collect(),
            candidates,
        })
    }

    /// Makes a new, empty store for copies on a drive. Copies stay off until the recovery key is
    /// made and typed back. A drive that this server used before goes on with its copies.
    ///
    /// # Errors
    /// The drive cannot be chosen, is away, or is the drive of the system, or the server can no
    /// longer open its own copies on it.
    pub fn add_place(&self, file_system: &str, name: &str) -> Result<OnePlace, Failure> {
        require_name(name)?;
        let _lock = self.lock()?;
        let mut config = self.config()?;
        let drive = self.free_drive(file_system, &config)?;
        if let Some(id) = self.add_again((&drive, name), &mut config)? {
            return self.one(id);
        }
        let id = Uuid::now_v7();
        let place = Chosen {
            id,
            name: name.into(),
            file_system: file_system.into(),
            model: drive.model,
            size_bytes: Some(drive.size_bytes),
            folder: id.to_string(),
            access: Access::ReadWrite,
            added_at: self.now(),
            key_made_at: None,
            key_checked_at: None,
            key_checked: None,
            key_pending: None,
        };
        let password = self.paths.password(id);
        recovery::write_password(&password)?;
        let made = self.open_new(&place).and_then(|opened| {
            opened.repository(self.engine).create()?;
            self.answered(&opened)
        });
        if let Err(failure) = made {
            // No copies exist that this password could open.
            let _ = fs::remove_file(&password);
            return Err(failure);
        }
        config.places.push(place);
        config.write(&self.paths.config())?;
        self.dated_now(id)?;
        self.one(id)
    }

    /// The month without a cleanup starts now, also when the clock turns out to be wrong.
    pub(super) fn dated_now(&self, id: Uuid) -> Result<(), Failure> {
        let clock = (self.clock)();
        self.remember(id, |known| known.dates_with(clock))
    }

    /// Opens the place and proves that the server can read its copies.
    ///
    /// # Errors
    /// The place is away, or its copies do not open.
    pub fn check_place(&self, id: Uuid) -> Result<OnePlace, Failure> {
        let _lock = self.lock()?;
        let config = self.config()?;
        let opened = self.open_and_compare(config.place(id)?)?;
        let read = opened.repository(self.engine).copies(None);
        self.trouble(id, read.as_ref().err().map(|failure| failure.reason))?;
        read?;
        self.one(id)
    }

    /// Stops the copies to this place. The copies on the drive stay, and the recovery key still
    /// opens them. The server keeps its own key and its record, for [`Self::add_place`].
    ///
    /// # Errors
    /// The place does not exist.
    pub fn forget_place(&self, id: Uuid) -> Result<OnePlace, Failure> {
        let _lock = self.lock()?;
        let answer = self.one(id)?;
        self.forget_now(id, &mut self.config()?)?;
        Ok(answer)
    }

    pub(super) fn one(&self, id: Uuid) -> Result<OnePlace, Failure> {
        let place = self.view(self.config()?.place(id)?, &self.state()?);
        Ok(OnePlace { place })
    }

    /// The drive with this file system, when it may become a place.
    pub(super) fn free_drive(
        &self,
        file_system: &str,
        config: &Config,
    ) -> Result<FoundDrive, Failure> {
        let drives = self.host.drives()?;
        let drive = drives
            .into_iter()
            .find(|drive| drive.file_system.as_deref() == Some(file_system))
            .ok_or(Failure::new(
                Reason::TargetAway,
                "This drive is not plugged in.",
            ))?;
        match problem(&drive, config) {
            None => Ok(drive),
            Some(Problem::InUse) => Err(Failure::refused("The server uses this drive itself.")),
            Some(Problem::AlreadyAdded) => Err(Failure::refused("This drive is a place already.")),
            Some(Problem::NotFormatted) => Err(Failure::refused(
                "The server cannot write to this drive. Format it on another computer first.",
            )),
        }
    }

    fn candidate(&self, drive: FoundDrive, config: &Config, look: bool) -> Candidate {
        let problem = problem(&drive, config);
        let seen = drive
            .file_system
            .as_deref()
            .filter(|_| problem.is_none() && look)
            .and_then(|file_system| self.peek(file_system).ok());
        Candidate {
            free_bytes: seen.map(|(free, _)| free),
            holds_copies: seen.is_some_and(|(_, copies)| copies),
            file_system: drive.file_system,
            model: drive.model,
            label: drive.label,
            format: drive.format,
            size_bytes: drive.size_bytes,
            problem,
        }
    }
}

fn problem(drive: &FoundDrive, config: &Config) -> Option<Problem> {
    let added = |place: &Chosen| Some(&place.file_system) == drive.file_system.as_ref();
    if config.places.iter().any(added) {
        Some(Problem::AlreadyAdded)
    } else if drive.in_use {
        Some(Problem::InUse)
    } else if drive.can_be_written() {
        None
    } else {
        Some(Problem::NotFormatted)
    }
}

pub(super) fn require_name(name: &str) -> Result<(), Failure> {
    let length = name.chars().count();
    let good = (1..=NAME_LIMIT).contains(&length)
        && name.trim() == name
        && !name.chars().any(char::is_control);
    good.then_some(())
        .ok_or(Failure::refused("Choose a name of 1 to 64 characters."))
}

pub(super) fn absent(file: &Path) -> Result<(), Failure> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(Failure::internal("A key file could not be removed."))
        }
        _ => durable::settle(file),
    }
}
