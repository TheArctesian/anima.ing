//! P1 in the model: the identity of a volume at attachment, for a first install. The applications
//! program has no such check today: Compose uses a volume of the name that exists (D1).

use super::{
    PROJECT,
    engine::Engine,
    proposal::{APP, Refusal, installed},
};

const DB: &str = "anima-0192f6b07c1e7a3b9d2f4e5a6b7c8d9e_db";
const MEDIA: &str = "anima-0192f6b07c1e7a3b9d2f4e5a6b7c8d9e_media";
const VOLUMES: [(&str, &str); 2] = [(DB, "mark-db-1"), (MEDIA, "mark-media-1")];

#[test]
fn h182_a_fresh_volume_is_recorded_with_its_mark_and_its_container_starts() {
    let mut engine = Engine::default();
    let recorded = installed(&mut engine, PROJECT, &VOLUMES, |_| ()).expect("attached");
    for (name, mark) in VOLUMES {
        let now = engine.identity(name).expect("made");
        assert_eq!(now.mark.as_deref(), Some(mark));
        assert!(recorded.contains(now));
    }
    assert!(engine.containers().all(|container| container.running));
    assert_eq!(engine.started(), [APP]);
}

/// A volume of the name existed before the install: retained by an earlier removal, or made by
/// a person or a different program, with the project label or without it.
#[test]
fn h182_a_volume_that_existed_under_the_name_is_refused_and_left_as_it_was() {
    for project in [Some(PROJECT), None] {
        let mut engine = Engine::default();
        let before = engine.volume_create(MEDIA, (project, None));
        let refused = installed(&mut engine, PROJECT, &VOLUMES, |_| ());
        assert_eq!(refused, Err(Refusal::NameTaken), "{project:?}");
        assert_eq!(engine.identity(MEDIA), Some(&before), "{project:?}");
        assert_eq!(
            engine.identity(DB),
            None,
            "the volume that the attempt made is removed"
        );
        assert_eq!(engine.containers().count(), 0, "{project:?}");
        assert!(engine.started().is_empty(), "nothing started: {project:?}");
    }
}

/// Between the creation of the volumes and the creation of the container, a different program
/// removes a volume and makes it again under the same name: with a copy of the mark, or none.
#[test]
fn h182_a_volume_replaced_before_its_container_attaches_is_refused_before_any_start() {
    for mark in [Some("mark-db-1"), None] {
        let mut engine = Engine::default();
        let mut replacement = None;
        let refused = installed(&mut engine, PROJECT, &VOLUMES, |engine| {
            engine.replace(DB, mark);
            replacement = engine.identity(DB).cloned();
        });
        assert_eq!(refused, Err(Refusal::NameTaken), "{mark:?}");
        assert_eq!(
            engine.identity(DB),
            replacement.as_ref(),
            "the replacement is not removed"
        );
        assert_eq!(engine.identity(MEDIA), None, "{mark:?}");
        assert_eq!(
            engine.containers().count(),
            0,
            "no container stays: {mark:?}"
        );
        assert!(engine.started().is_empty(), "nothing started: {mark:?}");
    }
}
