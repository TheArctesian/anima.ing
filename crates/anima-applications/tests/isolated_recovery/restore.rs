//! Two models of the way back with data. [`in_place`] is the copy back of K10 version 0.6
//! Section 6.4.9: it empties each live volume first. [`isolated`] is the restore that H175
//! proposes: it copies into new places that no container of the project uses, checks them and
//! stops. The switch to the restored places is a different item with its own approval.

use super::{
    cause::{Cause, Outcome},
    engine::{Attempt, Engine, Place},
    transfer::{self, Check, Manifest, Measure},
    update::copy_of,
};

pub(crate) struct Restore {
    /// The ID of the item. Each item is one attempt; the hub never sends an item again.
    pub(crate) attempt: &'static str,
    pub(crate) deadline: u64,
    pub(crate) limit: u64,
    pub(crate) check: Check,
}

/// The result of [`in_place`], an `application_back` with `data` true.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct WayBack {
    pub(crate) outcome: Outcome,
    /// The result member `dataRestored` of K10 Section 6.4.9: each folder was copied back.
    pub(crate) data_restored: bool,
}

impl WayBack {
    const fn ended(outcome: Outcome) -> Self {
        Self {
            outcome,
            data_restored: false,
        }
    }
}

/// The result of [`isolated`], the proposed `application_restore`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Restored {
    pub(crate) outcome: Outcome,
    /// The proposed result member `restore.verified`: each destination agrees with
    /// `copies.json`. The live application still uses its own places.
    pub(crate) verified: bool,
}

impl Restored {
    const fn ended(outcome: Outcome) -> Self {
        Self {
            outcome,
            verified: false,
        }
    }
}

/// K10 version 0.6 Section 6.4.9 with `data` true.
pub(crate) fn in_place(engine: &mut Engine, restore: &Restore) -> WayBack {
    let (Some(kept), Some(manifest)) = (engine.kept.clone(), engine.manifest.clone()) else {
        return WayBack::ended(Outcome::Refused(Cause::NothingKept));
    };
    engine.stop();
    // `up --no-start` of the kept version.
    kept.clone_into(&mut engine.project.digests);
    for (key, (place, _)) in &manifest.folders {
        engine.empty(place);
        if let Err(stop) = transfer::copy(engine, (&copy_of(key), place), restore.deadline) {
            // The containers stay stopped; the copy and the kept version stay.
            return WayBack::ended(Outcome::Failed(Cause::of(stop)));
        }
    }
    engine.start(&kept);
    WayBack {
        outcome: Outcome::Succeeded,
        data_restored: true,
    }
}

/// The place of the restored copy of one mount: a new volume for a volume, a new folder below
/// `restores/<attempt>/` for a bind folder. No container of the project mounts it.
pub(crate) fn destination(attempt: &str, key: &str, source: &Place) -> Place {
    match source {
        Place::Volume(_) => Place::Volume(format!("anima-restore-{attempt}-{key}")),
        Place::Folder(_) => Place::Folder(format!("restores/{attempt}/{key}")),
    }
}

/// The restore into isolated storage that H175 proposes. It never stops, changes or starts the
/// project, and it never changes a live place, `copies/` or the kept version.
pub(crate) fn isolated(engine: &mut Engine, restore: &Restore) -> Restored {
    let manifest = match admitted(engine, restore) {
        Ok(manifest) => manifest,
        Err(cause) => return Restored::ended(Outcome::Refused(cause)),
    };
    retire_leftovers(engine);
    engine
        .attempts
        .insert(restore.attempt.to_owned(), Attempt::Started);
    let mut made = Vec::new();
    let copied = restored_into(engine, restore, &manifest, &mut made);
    // The containers first: Docker does not remove a volume that a container mounts.
    engine.remove_helpers(restore.attempt);
    let state = if copied.is_ok() {
        Attempt::Verified
    } else {
        for place in &made {
            engine.remove(place);
        }
        Attempt::Failed
    };
    engine.attempts.insert(restore.attempt.to_owned(), state);
    match copied {
        Ok(()) => Restored {
            outcome: Outcome::Succeeded,
            verified: true,
        },
        Err(cause) => Restored::ended(Outcome::Failed(cause)),
    }
}

/// Each check before the program makes a place.
fn admitted(engine: &Engine, restore: &Restore) -> Result<Manifest, Cause> {
    let manifest = engine
        .kept
        .as_ref()
        .and(engine.manifest.clone())
        .ok_or(Cause::NothingKept)?;
    if engine.attempts.contains_key(restore.attempt) {
        return Err(Cause::NameTaken);
    }
    let (mut on_engine, mut in_folder) = (0, 0);
    for (key, (source, measure)) in &manifest.folders {
        if !restore
            .check
            .agrees(measure, &Measure::of(&engine.tree(&copy_of(key))))
        {
            return Err(Cause::CopyUnverified);
        }
        match source {
            Place::Volume(_) => on_engine += measure.bytes(),
            Place::Folder(_) => in_folder += measure.bytes(),
        }
    }
    for (needed, sample) in [
        (on_engine, Place::volume("")),
        (in_folder, Place::folder("")),
    ] {
        let free = engine.free(&sample).ok_or(Cause::CopyNotPossible)?;
        if free.saturating_sub(needed) < restore.limit {
            return Err(Cause::LimitDisk);
        }
    }
    Ok(manifest)
}

/// Deletes the containers and then the places of each earlier attempt that did not end
/// verified, for example after the program stopped during a copy, and keeps its record as
/// failed so that its ID stays used. A place that no attempt made is never deleted.
fn retire_leftovers(engine: &mut Engine) {
    let unverified: Vec<String> = engine
        .attempts
        .iter()
        .filter(|(_, state)| **state != Attempt::Verified)
        .map(|(attempt, _)| attempt.clone())
        .collect();
    for attempt in &unverified {
        engine.remove_helpers(attempt);
    }
    let leftovers: Vec<Place> = engine
        .trees
        .iter()
        .filter(|(_, tree)| {
            tree.attempt
                .as_ref()
                .is_some_and(|attempt| unverified.contains(attempt))
        })
        .map(|(place, _)| place.clone())
        .collect();
    for place in &leftovers {
        engine.remove(place);
    }
    for attempt in unverified {
        engine.attempts.insert(attempt, Attempt::Failed);
    }
}

fn restored_into(
    engine: &mut Engine,
    restore: &Restore,
    manifest: &Manifest,
    made: &mut Vec<Place>,
) -> Result<(), Cause> {
    for (key, (source, measure)) in &manifest.folders {
        let target = destination(restore.attempt, key, source);
        made_new(engine, &target, restore.attempt)?;
        made.push(target.clone());
        // A created container of the kept version, with the label of the attempt, that mounts
        // only the destination and never starts.
        engine.create_helper(restore.attempt, &target);
        transfer::copy(engine, (&copy_of(key), &target), restore.deadline).map_err(Cause::of)?;
        if !restore
            .check
            .agrees(measure, &Measure::of(&engine.tree(&target)))
        {
            return Err(Cause::RestoreUnverified);
        }
    }
    Ok(())
}

/// Docker can return a volume that exists under the name: the program writes only into a place
/// that carries the label of this attempt and holds no file.
fn made_new(engine: &mut Engine, target: &Place, attempt: &str) -> Result<(), Cause> {
    match target {
        Place::Volume(name) => engine.create_volume(name, attempt),
        Place::Folder(_) => {
            if !engine.create_folder(target, Some(attempt)) {
                return Err(Cause::NameTaken);
            }
        }
    }
    let ours = engine
        .trees
        .get(target)
        .is_some_and(|tree| tree.attempt.as_deref() == Some(attempt) && tree.files.is_empty());
    if ours { Ok(()) } else { Err(Cause::NameTaken) }
}
