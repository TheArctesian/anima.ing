//! A model of the copy step of `application_apply` as K10 version 0.6 Section 6.4.6 accepts it:
//! check the disk, stop, copy each mount beside the old copy, check, then replace the old copy
//! and start the new version; or delete the new copy and start the version that ran before.

use super::{
    cause::{Cause, Outcome},
    engine::{Engine, Place},
    transfer::{self, Check, Manifest, Measure},
};

pub(crate) struct Update {
    pub(crate) digests: &'static str,
    pub(crate) deadline: u64,
    /// The own limit of free disk of the machine (K10 Section 6.4.4).
    pub(crate) limit: u64,
    pub(crate) check: Check,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Updated {
    pub(crate) outcome: Outcome,
    /// The result member `copied` of K10 Section 7.
    pub(crate) copied: bool,
}

pub(crate) fn copy_of(key: &str) -> Place {
    Place::Folder(format!("copies/{key}"))
}

fn next_of(key: &str) -> Place {
    Place::Folder(format!("copies.next/{key}"))
}

pub(crate) fn update(engine: &mut Engine, update: &Update) -> Updated {
    if let Err(cause) = disk_checked(engine, update.limit) {
        return Updated {
            outcome: Outcome::Refused(cause),
            copied: false,
        };
    }
    let previous = engine.project.digests.clone();
    engine.stop();
    match copied(engine, update) {
        Ok(manifest) => {
            replace(engine, manifest, previous);
            engine.start(update.digests);
            Updated {
                outcome: Outcome::Succeeded,
                copied: true,
            }
        }
        Err(cause) => {
            let keys: Vec<String> = engine.project.mounts.keys().cloned().collect();
            for key in keys {
                engine.remove(&next_of(&key));
            }
            engine.start(&previous);
            Updated {
                outcome: Outcome::Failed(cause),
                copied: false,
            }
        }
    }
}

/// Before the stop: the sizes of the mounts against the free disk of the folder of the
/// application, which holds `copies/`.
fn disk_checked(engine: &Engine, limit: u64) -> Result<(), Cause> {
    let mut needed = 0;
    for place in engine.project.mounts.values() {
        needed += engine.size(place).ok_or(Cause::CopyNotPossible)?;
    }
    let free = engine.free(&copy_of("any")).ok_or(Cause::CopyNotPossible)?;
    if free.saturating_sub(needed) < limit {
        return Err(Cause::LimitDisk);
    }
    Ok(())
}

fn copied(engine: &mut Engine, update: &Update) -> Result<Manifest, Cause> {
    let mut manifest = Manifest::default();
    for (key, place) in engine.project.mounts.clone() {
        let next = next_of(&key);
        engine.create_folder(&next, None);
        transfer::copy(engine, (&place, &next), update.deadline).map_err(Cause::of)?;
        let source = Measure::of(&engine.tree(&place));
        if !update
            .check
            .agrees(&source, &Measure::of(&engine.tree(&next)))
        {
            return Err(Cause::StepFailed);
        }
        manifest.folders.insert(key, (place, source));
    }
    Ok(manifest)
}

/// The old copy, `copies.json` and the kept version change together, after the check.
fn replace(engine: &mut Engine, manifest: Manifest, previous: String) {
    if let Some(old) = engine.manifest.take() {
        for key in old.folders.keys() {
            engine.remove(&copy_of(key));
        }
    }
    for key in manifest.folders.keys() {
        engine.rename(&next_of(key), &copy_of(key));
    }
    engine.manifest = Some(manifest);
    engine.kept = Some(previous);
}
