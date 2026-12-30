//! H107 and H88 in the model: a purge (`application_remove` with `volumes` true) after a preview.
//! The real planner `work::removal::removed` makes the plan; its Docker commands run on the model.
//! The preview read and the check P2 are the proposals of the record, not the product.

use std::collections::BTreeSet;

use anima_applications::{Plan, Removal, work::removal::removed};

use super::{
    ADOPTED, APPLICATION, PROJECT, World,
    engine::{Engine, Identity, Mounting},
    proposal::{APP, Refusal, measured, purge_checked},
};

const DB: &str = "anima-0192f6b07c1e7a3b9d2f4e5a6b7c8d9e_db";
/// A volume of an earlier version of the application that no container mounts now.
const OLD: &str = "anima-0192f6b07c1e7a3b9d2f4e5a6b7c8d9e_old";
const CACHE: &str = "tracks_cache";
const TRACKS: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const SECOND: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";

/// The application runs with `DB`; `OLD` has its project label and no container; the adopted
/// project has a volume of its own.
fn machine() -> Engine {
    let mut engine = Engine::default();
    engine.volume_create(DB, (Some(PROJECT), Some("mark-db")));
    engine.volume_create(OLD, (Some(PROJECT), Some("mark-old")));
    engine.volume_create(CACHE, (Some(ADOPTED), None));
    engine.container_create(APP, ("anima-app-1", PROJECT), &[DB]);
    engine.container_create(TRACKS, ("tracks-web-1", ADOPTED), &[CACHE]);
    engine
}

fn plan(world: &World, engine: &Engine) -> Plan {
    let removal = Removal {
        application: APPLICATION.to_owned(),
        volumes: true,
        images: false,
    };
    removed(&removal, &world.facts(&engine.inventory())).expect("a purge by the project label")
}

/// The proposed purge: P2 first, then the real plan. True when each step of the plan succeeded.
fn purged(
    world: &World,
    engine: &mut Engine,
    reviewed: &BTreeSet<Identity>,
) -> Result<bool, Refusal> {
    purge_checked(engine, PROJECT, reviewed)?;
    let plan = plan(world, engine);
    Ok(engine.run(&plan))
}

fn names(identities: &BTreeSet<Identity>) -> BTreeSet<String> {
    identities
        .iter()
        .map(|identity| identity.name.clone())
        .collect()
}

#[test]
fn h182_a_purge_of_the_reviewed_volumes_removes_them_and_counts_each() {
    let world = World::new();
    let mut engine = machine();
    let reviewed = engine.of_the_project(PROJECT);
    assert_eq!(purged(&world, &mut engine, &reviewed), Ok(true));
    assert_eq!(engine.of_the_project(PROJECT), BTreeSet::new());
    assert_eq!(measured(&names(&reviewed), &engine), 2);
    assert!(
        engine.identity(CACHE).is_some(),
        "the volume of the adopted project stays"
    );
}

/// The negative control: today the real plan of a purge compares no reviewed set. It removes a
/// replacement that nobody reviewed, and it stops at a volume that a second installation
/// mounts after it removed the container of the application and the other volume.
#[test]
fn h182_today_a_purge_removes_a_replacement_and_stops_at_a_shared_volume() {
    let world = World::new();
    let mut engine = machine();
    engine.replace(OLD, None);
    assert!(engine.run(&plan(&world, &engine)));
    assert_eq!(engine.identity(OLD), None, "the replacement is removed");

    let mut engine = machine();
    engine.container_create(SECOND, ("tracks-backup-1", ADOPTED), &[DB]);
    assert!(!engine.run(&plan(&world, &engine)), "the volume step fails");
    assert!(engine.identity(DB).is_some() && engine.identity(OLD).is_none());
    let of_the_application = |container: &Mounting| container.project.as_deref() == Some(PROJECT);
    assert!(
        !engine.containers().any(of_the_application),
        "its container is already gone"
    );
}
