//! Disposable tests of task H175 (HOST-054, R-689, K10 Sections 6.4.5, 6.4.6 and 6.4.9). They
//! test a model, not the applications program: the copy before an update and the way back with
//! data, on a synthetic engine. They run no Docker and write no disk. The model has no live
//! writer: the running application writes nothing while a copy or a restore runs, so a full
//! disk comes only from the fault of a test. The review record
//! `docs/research/hosting/h175-isolated-recovery.md` says what they prove and what they do not.
//! Delete these tests when the tests of the real plan and executor land: H61 for the copy step,
//! H190 for the isolated restore.

#[path = "isolated_recovery/cause.rs"]
mod cause;
#[path = "isolated_recovery/engine.rs"]
mod engine;
#[path = "isolated_recovery/restore.rs"]
mod restore;
#[path = "isolated_recovery/restoring.rs"]
mod restoring;
#[path = "isolated_recovery/transfer.rs"]
mod transfer;
#[path = "isolated_recovery/update.rs"]
mod update;
#[path = "isolated_recovery/updating.rs"]
mod updating;

use std::collections::BTreeMap;

use engine::{Engine, Faults, Files, Place, Project, Tree};
use transfer::{Manifest, Measure};
use update::copy_of;

const VOLUME: &str = "anima-0192f6b07c1e7a3b9d2f4e5a6b7c8d9e_db";
const BIND: &str = "binds/uploads";
const NEWER: &str = "sha256:newer";
const EARLIER: &str = "sha256:earlier";
/// The own limit of free disk of the machine (K10 Section 6.4.4).
const LIMIT: u64 = 10_000;
/// A file that only the newer version wrote; no copy holds it.
const WRITTEN_AFTER_THE_UPDATE: &str = "pg/newer";

fn files(entries: &[(&str, &[u8])]) -> Files {
    entries
        .iter()
        .map(|(path, bytes)| ((*path).to_owned(), bytes.to_vec()))
        .collect()
}

fn tree(files: Files) -> Tree {
    Tree {
        attempt: None,
        files,
    }
}

/// One application after an update with `keep` 1: the newer version runs on a volume and a
/// bind folder, and `copies/` holds the data of the moment before that update.
fn machine() -> Engine {
    let live_volume = files(&[
        ("pg/base/1", &[b'n'; 4000]),
        (WRITTEN_AFTER_THE_UPDATE, b"written by the newer version"),
        ("pg/wal/1", &[b'w'; 2000]),
    ]);
    let live_bind = files(&[("a.png", &[b'u'; 3000]), ("b.png", &[b'v'; 1000])]);
    let copied_volume = files(&[("pg/base/1", &[b'o'; 4000]), ("pg/wal/1", &[b'x'; 2000])]);
    let copied_bind = files(&[("a.png", &[b'p'; 3000])]);
    let manifest = Manifest {
        folders: BTreeMap::from([
            (
                "db".to_owned(),
                (Place::volume(VOLUME), Measure::of(&copied_volume)),
            ),
            (
                "uploads".to_owned(),
                (Place::folder(BIND), Measure::of(&copied_bind)),
            ),
        ]),
    };
    Engine {
        trees: BTreeMap::from([
            (Place::volume(VOLUME), tree(live_volume)),
            (Place::folder(BIND), tree(live_bind)),
            (copy_of("db"), tree(copied_volume)),
            (copy_of("uploads"), tree(copied_bind)),
        ]),
        free_volumes: 100_000,
        free_folders: 100_000,
        project: Project {
            running: true,
            digests: NEWER.to_owned(),
            mounts: BTreeMap::from([
                ("db".to_owned(), Place::volume(VOLUME)),
                ("uploads".to_owned(), Place::folder(BIND)),
            ]),
        },
        kept: Some(EARLIER.to_owned()),
        manifest: Some(manifest),
        helpers: BTreeMap::new(),
        attempts: BTreeMap::new(),
        faults: Faults::default(),
        ticks: 0,
        written: 0,
        stops: 0,
    }
}

/// Each place and record that the running application, its update and its way back depend on:
/// the project and its run state, each live volume and bind folder, `copies/`, `copies.json` and
/// the kept version. Only the places of a restore attempt are left out.
#[derive(Debug, PartialEq, Eq)]
struct Live {
    project: Project,
    kept: Option<String>,
    manifest: Option<Manifest>,
    places: BTreeMap<Place, Tree>,
}

fn is_restore_place(place: &Place) -> bool {
    match place {
        Place::Volume(name) => name.starts_with("anima-restore-"),
        Place::Folder(path) => path.starts_with("restores/"),
    }
}

fn live(engine: &Engine) -> Live {
    Live {
        project: engine.project.clone(),
        kept: engine.kept.clone(),
        manifest: engine.manifest.clone(),
        places: engine
            .trees
            .iter()
            .filter(|(place, _)| !is_restore_place(place))
            .map(|(place, tree)| (place.clone(), tree.clone()))
            .collect(),
    }
}

fn restore_places(engine: &Engine) -> Vec<&Place> {
    engine
        .trees
        .keys()
        .filter(|place| is_restore_place(place))
        .collect()
}
