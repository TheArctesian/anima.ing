//! A drive that was pulled out while it was in use.
use anima_os_bring_over::Error;
use serde_json::json;

use super::asks_again;
use crate::world::World;

#[test]
fn a_drive_that_was_not_closed_well_is_named() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    world.host.unclean.set(true);
    let job = world.ready(&["one/a"]);
    let warnings = json!([{ "code": "not_closed_well" }]);
    assert_eq!(world.job(job)["check"]["warnings"], warnings);
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_folder_that_a_drive_lost_when_it_was_pulled_out_is_not_called_absent() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    for (unclean, code) in [(false, "not_found"), (true, "not_closed_well")] {
        world.host.unclean.set(unclean);
        let job = world.start(&["one/newest"]);
        world.run(job);
        let state = (world.state(job), world.error(job));
        assert_eq!(state, ("failed".into(), code.into()));
    }
}

#[test]
fn a_drive_that_must_be_closed_first_ends_a_check_and_only_stops_a_copy() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    let copy = world.approved(&["one/a"]);
    let check = world.start(&["one/a"]);
    world.on_attach(|_| Err(Error::NotClosedWell));
    for (job, state) in [(copy, "interrupted"), (check, "failed")] {
        world.run(job);
        let found = (world.state(job), world.error(job));
        assert_eq!(found, (state.into(), "not_closed_well".into()));
    }
    world.on_attach(|_| Ok(()));
    world.change("resume", copy).unwrap();
    world.run(copy);
    assert_eq!(world.state(copy), "done");
}

#[test]
fn a_drive_that_was_pulled_out_since_the_check_asks_again() {
    let world = World::new();
    world.write("source/one/a/f", "x");
    let job = world.approved(&["one/a"]);
    world.host.unclean.set(true);
    world.run(job);
    asks_again(&world, job);
}
