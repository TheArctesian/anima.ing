//! The recovery key: 160 random bits that only the person has. It opens the copies when the
//! server is lost. It is shown once and never written to a drive of this server.
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use uuid::Uuid;

use super::{Backup, config::Chosen, places::Opened};
use crate::{
    answer::{Checked, NewKey},
    durable,
    failure::{Failure, Reason},
    place::Place,
    restic::KeyOf,
};

pub(super) const WARNING: &str = "If you lose both this server and this key, the copies are lost. \
    Nobody can open them, and Anima cannot help.";
/// No I, L, O or U, which people confuse with other signs.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const KEY_BYTES: usize = 20;
const KEY_LETTERS: usize = 32;
const GROUP: usize = 4;

impl Backup<'_> {
    /// Makes a recovery key and shows it, once. An earlier key that was typed back opens the copies
    /// until the new one is typed back too.
    ///
    /// # Errors
    /// The place is away or read-only.
    pub fn create_key(&self, id: Uuid) -> Result<NewKey, Failure> {
        let _lock = self.lock()?;
        let mut config = self.config()?;
        let opened = self.open(config.place(id)?)?;
        let key = new_key()?;
        let file = self.typed(&key)?;
        let server = self.server_name();
        let repository = opened.repository(self.engine);
        repository.add_key(&file.0, (KeyOf::Person, &server))?;
        let made = self.key_in(&opened, &file.0)?;
        let place = config.place_mut(id)?;
        place.key_made_at = Some(self.now());
        place.key_pending = Some(made.clone());
        config.write(&self.paths.config())?;
        self.remember(id, |known| {
            if let Some(keys) = &mut known.keys {
                keys.insert(made);
            }
        })?;
        Ok(NewKey {
            place: id,
            recovery_key: key,
            warning: WARNING.into(),
        })
    }

    /// Proves that the typed key opens the copies, turns copies on, and ends the earlier recovery
    /// keys of this place.
    ///
    /// # Errors
    /// The place is away, or the key does not open it.
    pub fn check_key(&self, id: Uuid, typed: &str) -> Result<Checked, Failure> {
        let _lock = self.lock()?;
        let mut config = self.config()?;
        let opened = self.open(config.place(id)?)?;
        let file = self.typed(&normal(typed)?)?;
        let used = self.key_in(&opened, &file.0)?;
        let repository = opened.repository(self.engine);
        let mut there = repository.keys()?;
        there.retain(|key| key.is_of(KeyOf::Person));
        // To accept it would end the new key, which the person can believe to be the good one.
        if config
            .place(id)?
            .key_pending
            .as_ref()
            .is_some_and(|new| *new != used && there.iter().any(|key| key.id == *new))
        {
            return Err(Failure::new(
                Reason::KeyRefused,
                "This is an earlier key, which still works. Type the newest one, or make another.",
            ));
        }
        for key in there.iter().filter(|key| key.id != used) {
            repository.remove_key(key)?;
        }
        let now = self.now();
        let place = config.place_mut(id)?;
        place.key_checked_at = Some(now);
        place.key_checked = Some(used.clone());
        place.key_pending = None;
        config.write(&self.paths.config())?;
        self.remember(id, |known| known.keys = Some(BTreeSet::from([used])))?;
        self.trouble(id, None)?;
        Ok(Checked {
            place: id,
            checked_at: now,
            next_at: self.status()?.schedule.next_at,
            warning: WARNING.into(),
        })
    }

    /// Opens a place for work, and records which recovery keys open its copies now. When they
    /// cannot be read, what was known before stays, and the work goes on.
    pub(super) fn open_and_compare(&self, place: &Chosen) -> Result<Opened<'_>, Failure> {
        let opened = self.open(place)?;
        self.compare_keys(&opened)?;
        Ok(opened)
    }

    pub(super) fn compare_keys(&self, opened: &Opened<'_>) -> Result<(), Failure> {
        let Ok(keys) = opened.repository(self.engine).keys() else {
            return Ok(());
        };
        let people = keys.into_iter().filter(|key| key.is_of(KeyOf::Person));
        let there = people.map(|key| key.id).collect();
        self.remember(opened.id, |known| known.keys = Some(there))
    }

    /// The identifier of the key in `file`, when it opens the copies.
    pub(super) fn key_in(&self, opened: &Opened<'_>, file: &Path) -> Result<String, Failure> {
        let place = Place {
            password_file: file.to_owned(),
            read_only: true,
            ..opened.place.clone()
        };
        let never = std::sync::atomic::AtomicBool::new(false);
        let keys = self.engine.at(&place, &never).keys()?;
        keys.into_iter()
            .find(|key| key.current)
            .map(|key| key.id)
            .ok_or(Reason::KeyRefused.into())
    }

    /// Holds a typed key in memory files only, for restic to read, until the answer.
    pub(super) fn typed(&self, key: &str) -> Result<Typed, Failure> {
        let folder = self.paths.typed_keys();
        durable::folder(&folder)?;
        let file = Typed(folder.join(format!("{}.typed", Uuid::now_v7())));
        write_secret(&file.0, key)?;
        Ok(file)
    }
}

/// A file that goes away with this value.
pub(super) struct Typed(pub PathBuf);

impl Drop for Typed {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub(super) fn write_password(file: &Path) -> Result<(), Failure> {
    let mut text = String::new();
    for byte in random::<32>()? {
        text.push(char::from(LETTERS[usize::from(byte >> 4)]));
        text.push(char::from(LETTERS[usize::from(byte & 15)]));
    }
    durable::folder(file.parent().unwrap_or(file))?;
    write_secret(file, &text)
}

/// The new file is private from its first byte.
pub(super) fn write_secret(file: &Path, secret: &str) -> Result<(), Failure> {
    durable::replace(file, secret.as_bytes())
        .map_err(|_| Failure::internal("A key file could not be written."))
}

fn random<const COUNT: usize>() -> Result<[u8; COUNT], Failure> {
    let mut bytes = [0; COUNT];
    getrandom::fill(&mut bytes)
        .map_err(|_| Failure::internal("The system gave no random numbers."))?;
    Ok(bytes)
}

fn new_key() -> Result<String, Failure> {
    Ok(written(&random::<KEY_BYTES>()?))
}

/// Five bits make one letter, so 20 bytes make 32 letters.
fn written(bytes: &[u8; KEY_BYTES]) -> String {
    let bit = |at: usize| usize::from(bytes[at / 8] >> (7 - at % 8) & 1);
    let letters: Vec<u8> = (0..KEY_LETTERS)
        .map(|letter| (0..5).fold(0, |value, at| value << 1 | bit(letter * 5 + at)))
        .map(|value| LETTERS[value])
        .collect();
    grouped(&letters)
}

fn grouped(letters: &[u8]) -> String {
    let groups: Vec<_> = letters.chunks(GROUP).map(String::from_utf8_lossy).collect();
    groups.join("-")
}

/// Accepts a key as people type it: small letters, other spaces, and the signs that look alike.
pub(super) fn normal(typed: &str) -> Result<String, Failure> {
    let letters: Vec<u8> = typed
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace() && *byte != b'-')
        .map(|byte| match byte.to_ascii_uppercase() {
            b'I' | b'L' => b'1',
            b'O' => b'0',
            letter => letter,
        })
        .collect();
    let complete =
        letters.len() == KEY_LETTERS && letters.iter().all(|letter| LETTERS.contains(letter));
    complete.then(|| grouped(&letters)).ok_or(Failure::new(
        Reason::KeyRefused,
        "This is not a complete recovery key. It has 8 groups of 4 signs.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_holds_all_of_its_160_bits() {
        assert_eq!(written(&[0; 20]), ["0000"; 8].join("-"));
        assert_eq!(written(&[255; 20]), ["ZZZZ"; 8].join("-"));
        let mut one = [0; 20];
        one[19] = 1;
        assert!(written(&one).ends_with("0001"));
        one[0] = 128;
        assert!(written(&one).starts_with("G000"));
        assert_ne!(new_key().unwrap(), new_key().unwrap());
    }

    #[test]
    fn a_key_is_read_as_people_type_it() {
        let key = "ANMA-0011-SAMP-1E00-N0TA-REA1-KEY0-0000";
        assert_eq!(normal(key).unwrap(), key);
        let typed = " anma ooil samp-lEoo nota real keyo oooo\n";
        assert_eq!(normal(typed).unwrap(), key);
        for wrong in ["", "ANMA", &key.replace('N', "U"), &format!("{key}0")] {
            assert_eq!(normal(wrong).unwrap_err().reason, Reason::KeyRefused);
        }
    }
}
