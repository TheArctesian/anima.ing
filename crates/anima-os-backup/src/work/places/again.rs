//! Forget a place, and choose it again later with the copies that it holds.
use std::collections::BTreeSet;

use uuid::Uuid;

use super::{
    super::{
        Backup, FoundDrive,
        config::{Chosen, Config},
    },
    absent, stores,
};
use crate::{
    answer::Access,
    failure::{Failure, Reason},
    restic::KeyOf,
};

impl Backup<'_> {
    pub(super) fn forget_now(&self, id: Uuid, config: &mut Config) -> Result<(), Failure> {
        let place = config.place(id)?.clone();
        config.places.retain(|known| known.id != id);
        // The key of a place that only reads is the typed one, which is not stored.
        if place.access == Access::ReadWrite {
            config.forgotten.push(place);
        }
        config.write(&self.paths.config())?;
        absent(&self.paths.typed_key(id))
    }

    /// Takes the forgotten place on this drive back, when its copies are still there.
    pub(super) fn add_again(
        &self,
        (drive, name): (&FoundDrive, &str),
        config: &mut Config,
    ) -> Result<Option<Uuid>, Failure> {
        let here = |place: &&Chosen| Some(&place.file_system) == drive.file_system.as_ref();
        let Some(mut place) = config.forgotten.iter().rev().find(here).cloned() else {
            return Ok(None);
        };
        let opened = self.mounted(&place)?;
        if !stores(opened.top()).contains(&place.folder) {
            return Ok(None);
        }
        let read = opened.repository(self.engine).copies(None);
        read.map_err(|failure| match failure.reason {
            Reason::KeyRefused | Reason::Internal => Failure::new(
                Reason::NeedsPerson,
                "This server can no longer open its earlier copies on this drive. Open them with \
                 their recovery key.",
            ),
            _ => failure,
        })?;
        let keys = opened.repository(self.engine).keys()?;
        let people = keys.into_iter().filter(|key| key.is_of(KeyOf::Person));
        let there = people.map(|key| key.id).collect();
        same_keys(&mut place, &there);
        self.remember(place.id, |known| known.keys = Some(there))?;
        self.answered(&opened)?;
        self.trouble(place.id, None)?;
        let id = place.id;
        place.name = name.into();
        config.forgotten.retain(|known| known.id != id);
        config.places.push(place);
        config.write(&self.paths.config())?;
        Ok(Some(id))
    }
}

/// Another server can have changed the recovery keys while the drive was away. The key that the
/// person has is then not known to open the copies, so it must be typed back again.
fn same_keys(place: &mut Chosen, there: &BTreeSet<String>) {
    let known: BTreeSet<_> = [&place.key_checked, &place.key_pending]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    if known != *there {
        place.key_checked_at = None;
        place.key_checked = None;
        place.key_pending = None;
        place.key_made_at = place.key_made_at.filter(|_| !there.is_empty());
    }
}
