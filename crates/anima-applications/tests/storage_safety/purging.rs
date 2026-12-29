//! H107 and H88 in the model: a purge (`application_remove` with `volumes` true) after a preview.
//! The real planner `work::removal::removed` makes the plan; its Docker commands run on the model.
//! The preview read and the check P2 are the proposals of the record, not the product.

use std::collections::BTreeSet;

use anima_applications::{Plan, Removal, work::removal::removed};

use super::{
    ADOPTED, APPLICATION, PROJECT, World,
    engine::{Engine, Identity},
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

type Change = fn(&mut Engine);

const CHANGES: [(&str, Change); 5] = [
    ("replaced with a copy of its mark", |engine| {
        engine.replace(OLD, Some("mark-old"));
    }),
    ("replaced with no mark", |engine| engine.replace(OLD, None)),
    (
        "attached to a container of the second installation",
        |engine| {
            engine.container_create(SECOND, ("tracks-backup-1", ADOPTED), &[OLD]);
        },
    ),
    ("a new volume with the project label", |engine| {
        engine.volume_create(
            "anima-0192f6b07c1e7a3b9d2f4e5a6b7c8d9e_new",
            (Some(PROJECT), None),
        );
    }),
    ("a reviewed volume is gone", |engine| {
        engine.volume_rm(OLD).expect("not mounted");
    }),
];

#[test]
fn h182_a_purge_refuses_a_volume_set_that_changed_after_the_preview_and_changes_nothing() {
    let world = World::new();
    for (change, between) in CHANGES {
        let mut engine = machine();
        let reviewed = engine.of_the_project(PROJECT);
        between(&mut engine);
        let before = engine.clone();
        let outcome = purged(&world, &mut engine, &reviewed);
        assert_eq!(outcome, Err(Refusal::StorageChanged), "{change}");
        assert_eq!(engine, before, "{change}");
    }
}

/// R-849: a volume that a second installation mounts stays (D2), and the count leaves it out.
/// A name that a different program makes again before the read after the removal counts as
/// present, so the count is at most the number of volumes that the removal took away.
#[test]
fn h182_a_shared_volume_retained_by_a_second_installation_is_not_counted() {
    let mut engine = machine();
    let prior = names(&engine.of_the_project(PROJECT));
    engine.container_create(SECOND, ("tracks-backup-1", ADOPTED), &[DB]);
    engine.container_rm(APP);
    // D5: `compose down --volumes` tries each volume of the project and goes on after a refusal.
    let refused: Vec<&String> = prior
        .iter()
        .filter(|name| engine.volume_rm(name).is_err())
        .collect();
    assert_eq!(refused, [DB]);
    assert_eq!(
        measured(&prior, &engine),
        1,
        "the shared volume is not counted"
    );
    engine.volume_create(OLD, (Some(PROJECT), None));
    assert_eq!(
        measured(&prior, &engine),
        0,
        "a name made again counts as present"
    );
}
