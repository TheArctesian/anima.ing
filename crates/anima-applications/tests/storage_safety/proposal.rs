//! A model of the checks that the H182 review record proposes, not the applications program:
//! P1 (identity at attachment, Section 6.1), P2 (the reviewed volume set of a purge, Section 6.2),
//! P3 (the frozen IDs of a cleanup, Section 6.3), and the R-849 count as K10 Section 7 says it.

use std::collections::BTreeSet;

use super::engine::{Engine, Identity};

/// The one container of a first install in this model.
pub(crate) const APP: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The engine gave a volume that this attempt did not make (the existing cause `name_taken`).
    NameTaken,
    /// The volumes of a purge are not the reviewed ones (proposed cause `storage_changed`).
    StorageChanged,
    /// The frozen IDs of a cleanup that are absent or no longer eligible (proposed cause
    /// `cleanup_changed`).
    Stale(BTreeSet<String>),
}

/// P1, step 2: make the volume with a new mark, and keep it only when the engine returns that
/// mark. A volume that existed under the name has no mark or a different one (D1).
fn made(
    engine: &mut Engine,
    project: &str,
    (name, mark): (&str, &str),
) -> Result<Identity, Refusal> {
    let identity = engine.volume_create(name, (Some(project), Some(mark)));
    if identity.mark.as_deref() == Some(mark) {
        Ok(identity)
    } else {
        Err(Refusal::NameTaken)
    }
}

/// P1, step 4: after the containers of the project exist and before one starts, each volume
/// that one of them mounts has the identity that step 2 recorded, creation time included.
fn attached(engine: &Engine, project: &str, recorded: &BTreeSet<Identity>) -> Result<(), Refusal> {
    let mounted = engine
        .containers()
        .filter(|container| container.project.as_deref() == Some(project))
        .flat_map(|container| container.mounts.iter());
    for name in mounted {
        if !engine
            .identity(name)
            .is_some_and(|now| recorded.contains(now))
        {
            return Err(Refusal::NameTaken);
        }
    }
    Ok(())
}

/// After a refusal: the container of the attempt first (D2), then only the volumes that still
/// have the identity that this attempt recorded. A volume without it is never removed.
fn undone(engine: &mut Engine, recorded: &BTreeSet<Identity>) {
    engine.container_rm(APP);
    for identity in recorded {
        if engine.identity(&identity.name) == Some(identity) {
            engine
                .volume_rm(&identity.name)
                .expect("no other container mounts it");
        }
    }
}

/// The proposed first install of one project whose one container mounts each volume of
/// `volumes` (name and new mark). `between` is a different program that acts after the
/// volumes are made and before the container is created.
pub(crate) fn installed(
    engine: &mut Engine,
    project: &str,
    volumes: &[(&str, &str)],
    between: impl FnOnce(&mut Engine),
) -> Result<BTreeSet<Identity>, Refusal> {
    let mut recorded = BTreeSet::new();
    for &volume in volumes {
        match made(engine, project, volume) {
            Ok(identity) => recorded.insert(identity),
            Err(refusal) => {
                undone(engine, &recorded);
                return Err(refusal);
            }
        };
    }
    between(engine);
    let mounts: Vec<&str> = volumes.iter().map(|&(name, _)| name).collect();
    engine.container_create(APP, ("anima-app-1", project), &mounts);
    if let Err(refusal) = attached(engine, project, &recorded) {
        undone(engine, &recorded);
        return Err(refusal);
    }
    engine.start(project);
    Ok(recorded)
}

/// P2: before any step of a purge, the volumes with the project label are the reviewed ones
/// with the same identity, and no container outside the project mounts one of them.
pub(crate) fn purge_checked(
    engine: &Engine,
    project: &str,
    reviewed: &BTreeSet<Identity>,
) -> Result<(), Refusal> {
    let now = engine.of_the_project(project);
    let outside = |volume: &Identity| {
        engine
            .mounters(&volume.name)
            .iter()
            .any(|container| container.project.as_deref() != Some(project))
    };
    if now != *reviewed || now.iter().any(outside) {
        return Err(Refusal::StorageChanged);
    }
    Ok(())
}

/// The R-849 count (K10 Section 7): the prior names that a read after the removal does not find.
/// A name that the read finds counts as present, whatever its labels or creation time.
pub(crate) fn measured(prior: &BTreeSet<String>, engine: &Engine) -> usize {
    prior
        .iter()
        .filter(|name| engine.identity(name).is_none())
        .count()
}

/// The IDs of one cleanup by class. A network is held by its identifier, not by its name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Frozen {
    pub(crate) containers: BTreeSet<String>,
    pub(crate) networks: BTreeSet<String>,
    pub(crate) images: BTreeSet<String>,
}

/// P3: each frozen ID is still in the plan of now, or the whole cleanup is refused. The cleanup
/// removes only the frozen IDs: a candidate that the preview did not hold stays.
pub(crate) fn frozen_checked(frozen: &Frozen, now: &Frozen) -> Result<Frozen, Refusal> {
    let classes = [
        (&frozen.containers, &now.containers),
        (&frozen.networks, &now.networks),
        (&frozen.images, &now.images),
    ];
    let stale: BTreeSet<String> = classes
        .into_iter()
        .flat_map(|(was, is)| was.difference(is).cloned())
        .collect();
    if stale.is_empty() {
        Ok(frozen.clone())
    } else {
        Err(Refusal::Stale(stale))
    }
}
