use std::{
    fs,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::atomic::Ordering,
    thread,
};

use anima_os_backup::{
    Failure, Reason,
    answer::{Health, Runs},
    work::{Point, Shared as _},
};
use anima_os_jobs::{Journal, Name, State};

use uuid::Uuid;

use super::{
    months,
    restoring::restore,
    world::{BLUE, GIB, World},
};
use crate::real::wait_until;

/// A copy that takes long enough to stop it in the middle.
const SLOW: &str = r#"case "$*" in *" backup "*)
    touch "$here/started"
    trap 'exit 130' INT
    n=0; while [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); [ -e "$here/go" ] && break; done
    [ -e "$here/go" ] || exit 1;; esac"#;

/// Does `middle` while a copy of the server settings runs.
fn stopped(world: &World, middle: impl FnOnce() + Send) -> Result<Runs, Failure> {
    let (place, _) = world.ready_place();
    thread::scope(|scope| {
        scope.spawn(move || {
            wait_until("start of the copy", || {
                world.root.join("bin/started").exists()
            });
            middle();
        });
        let photos = world.folder("Photos", &[("a", "a")]);
        world.run(&format!("folder:{}", photos.id), place)
    })
}

fn journal(world: &World) -> Journal {
    Journal::open(&world.paths.jobs, Name::try_from("backup").unwrap()).unwrap()
}

/// The next try works, because nothing of the stopped one is in its way.
fn goes_on(world: &World) {
    assert_eq!(world.points(), 0);
    fs::write(world.root.join("bin/go"), "").unwrap();
    let place = world.with(|backup| backup.status()).unwrap().places[0].id;
    world.with(|backup| backup.run_due()).unwrap();
    for folder in ["server".to_owned()].iter().chain(&photos(world)) {
        world.run(folder, place).unwrap();
    }
    assert!(world.copies().copies.iter().all(|copy| copy.complete));
    assert_eq!(world.state(), Health::Ok);
}

fn photos(world: &World) -> Vec<String> {
    let status = world.with(|backup| backup.status()).unwrap();
    let things = status.things.iter().map(|row| row.thing.to_string());
    things
        .filter(|thing| thing.starts_with("folder:"))
        .collect()
}

#[test]
fn a_drive_that_is_pulled_out_in_the_middle_is_away() {
    let Some(world) = World::new("pulled out", SLOW) else {
        return;
    };
    let failure = stopped(&world, || {
        world.unplug(BLUE);
        fs::write(world.root.join("bin/go"), "").unwrap();
    });
    assert_eq!(failure.unwrap_err().reason, Reason::TargetAway);
    assert_eq!(world.state(), Health::TargetAway);
    let again = world.with(|backup| backup.run_due()).unwrap().runs;
    assert!(
        again
            .iter()
            .all(|run| run.reason == Some(Reason::TargetAway)),
        "{again:?}"
    );
    world.plug_again(BLUE);
    goes_on(&world);
}

#[test]
fn a_person_can_cancel_a_copy() {
    let Some(world) = World::new("cancel", SLOW) else {
        return;
    };
    let failure = stopped(&world, || {
        assert_eq!(world.state(), Health::Running);
        let jobs = journal(&world).list().unwrap();
        // Home groups the jobs of the backup by this word.
        assert!(
            jobs.iter()
                .all(|job| job.kind.as_str().starts_with("backup"))
        );
        let job = jobs
            .iter()
            .find(|job| job.state == State::Running)
            .unwrap()
            .id;
        world.with(|backup| backup.cancel(job)).unwrap();
    });
    assert_eq!(failure.unwrap_err().reason, Reason::Cancelled);
    let jobs = journal(&world).list().unwrap();
    assert!(
        jobs.iter().any(|job| job.state == State::Cancelled),
        "{jobs:?}"
    );
    goes_on(&world);
}

#[test]
fn a_copy_stops_when_the_server_gets_full() {
    let Some(world) = World::new("server full", SLOW) else {
        return;
    };
    let failure = stopped(&world, || {
        assert_eq!(world.points(), 1, "the copy reads from a point");
        world.free.store(4 * GIB, Ordering::Relaxed);
    });
    assert_eq!(failure.unwrap_err().reason, Reason::NoSpace);
    world.free.store(9 * GIB, Ordering::Relaxed);
    let started = world.root.join("bin/started");
    fs::remove_file(&started).unwrap();
    let place = world.with(|backup| backup.status()).unwrap().places[0].id;
    assert_eq!(
        world.run("server", place).unwrap_err().reason,
        Reason::NoSpace
    );
    assert!(!started.exists(), "a copy started without space");
    world.free.store(100 * GIB, Ordering::Relaxed);
    goes_on(&world);
}

fn point_of(folder: Uuid) -> Point {
    Point {
        folder,
        point: Uuid::now_v7(),
    }
}

#[test]
fn a_restart_cleans_up_after_a_power_loss() {
    let Some(world) = World::new("power loss", "") else {
        return;
    };
    let photos = world.folder("Photos", &[("a", "a")]);
    let (place, _) = world.ready_place();
    world.with(|backup| {
        let point = point_of(photos.id);
        backup.shared.add_point(&point).unwrap();
        let half = backup.shared.create("Photos (restored)", GIB).unwrap();
        let left = serde_json::json!({ "points": [point], "folders": [half.id] });
        fs::write(world.paths.state.join("unfinished.json"), left.to_string()).unwrap();
    });
    let half = world.paths.state.join("restores/a.unfinished");
    let whole = world.paths.state.join("restores/b");
    for folder in [&half, &whole] {
        fs::create_dir_all(folder).unwrap();
    }
    let file = half.with_file_name("c.unfinished");
    fs::write(&file, "").unwrap();
    assert_eq!(world.points(), 1);
    world.with(|backup| backup.recover()).unwrap();
    assert_eq!(world.points(), 0);
    assert_eq!(world.folder_names(), ["Photos"]);
    assert!(!half.exists() && !file.exists() && whole.exists());
    world.run("server", place).unwrap();
    assert_eq!(world.folder_names(), ["Photos"]);
}

#[test]
fn a_folder_can_go_to_removed_during_its_copy() {
    let Some(world) = World::new("removed in a copy", SLOW) else {
        return;
    };
    let copied = stopped(&world, || {
        world.change_folder("Photos", |folder| {
            folder.removed = Some(serde_json::json!({}));
        });
        fs::write(world.root.join("bin/go"), "").unwrap();
    });
    assert_eq!(copied.unwrap().runs[0].reason, None);
    goes_on(&world);
}

#[test]
fn leftovers_that_cannot_go_stop_no_other_work_and_are_tried_again() {
    let Some(world) = World::new("stuck leftovers", "") else {
        return;
    };
    let photos = world.folder("Photos", &[("a", "a")]);
    let thing = format!("folder:{}", photos.id);
    let (place, _) = world.ready_place();
    world.run(&thing, place).unwrap();
    let copy = world.copies().copies[0].copy.clone();
    let half = world.create("Photos (restored)", GIB).unwrap();
    let list = world.paths.state.join("unfinished.json");
    let left = serde_json::json!({ "points": [point_of(photos.id)], "folders": [half.id] });
    fs::write(&list, left.to_string()).unwrap();
    world.stuck.store(true, Ordering::Relaxed);

    world.with(|backup| backup.recover()).unwrap();
    world.later(chrono::TimeDelta::days(1));
    let runs = world.with(|backup| backup.run_due()).unwrap().runs;
    assert!(runs.len() == 3 && runs.iter().all(|run| run.reason.is_none()));
    world.run(&thing, place).unwrap();
    restore(&world, &copy, &thing, None).unwrap();
    world.with(|backup| backup.test(place, None)).unwrap();
    assert_eq!(world.points(), 3, "each copy of a folder left one");

    world.stuck.store(false, Ordering::Relaxed);
    world.with(|backup| backup.recover()).unwrap();
    assert_eq!(world.points(), 0);
    assert!(!world.folder_names().contains(&half.name));
    let left: serde_json::Value = serde_json::from_slice(&fs::read(&list).unwrap()).unwrap();
    assert_eq!(left, serde_json::json!({ "points": [], "folders": [] }));

    fs::write(&list, "{").unwrap();
    world.run(&thing, place).unwrap();
}

#[test]
fn a_power_loss_at_any_step_leaves_no_point_for_ever() {
    let world = months::world("");
    let photos = world.folder("Photos", &[("a", "a")]);
    let thing = format!("folder:{}", photos.id);
    let (place, _) = world.ready_place();
    let mut left = 0;
    for step in 1.. {
        world.power_lost_in.store(step, Ordering::Relaxed);
        let ended = catch_unwind(AssertUnwindSafe(|| world.run(&thing, place)));
        world.power_lost_in.store(0, Ordering::Relaxed);
        left += world.points();
        world.with(|backup| backup.recover()).unwrap();
        assert_eq!(world.points(), 0, "after a loss at step {step}");
        if ended.is_ok() {
            break;
        }
    }
    assert!(left > 0, "no loss came while there was a point");
}
