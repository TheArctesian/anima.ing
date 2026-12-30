//! A model of the checks that the H182 review record proposes, not the applications program:
//! P1 (identity at attachment, Section 6.1), P2 (the reviewed volume set of a purge, Section 6.2),
//! P3 (the frozen IDs of a cleanup, Section 6.3), and the R-849 count as K10 Section 7 says it.

use std::collections::BTreeSet;

use super::engine::{Engine, Identity};

/// The one container of a first install in this model.
pub(crate) const APP: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The volumes of a purge are not the reviewed ones (proposed cause `storage_changed`).
    StorageChanged,
    /// The frozen IDs of a cleanup that are absent or no longer eligible (proposed cause
    /// `cleanup_changed`).
    Stale(BTreeSet<String>),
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
