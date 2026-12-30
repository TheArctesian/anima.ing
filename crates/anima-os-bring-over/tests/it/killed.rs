//! A program that is killed in the middle, as at a power loss.
use std::process::{Command, Stdio};

use anima_os_bring_over::Error;
use serde_json::json;
use uuid::Uuid;

use crate::world::{NO_FILES, PASSWORD, World};

const ROOT: &str = "ANIMA_BRING_TEST_ROOT";
const JOB: &str = "ANIMA_BRING_TEST_JOB";
const STEP: &str = "ANIMA_BRING_TEST_STEP";

/// Not a test of its own: the unit, which dies when it opens the second share or places the files.
#[test]
#[ignore = "runs only as the other program"]
fn other_program() {
    let text = |name| std::env::var(name).expect(name);
    let world = World::again(text(ROOT).as_ref());
    if text(STEP) == "copy" {
        world.on_attach(|time| {
            if time == 2 {
                std::process::abort();
            }
            Ok(())
        });
    } else {
        *world.host.on_short_step.borrow_mut() = Box::new(|_| std::process::abort());
    }
    world.run(text(JOB).parse().expect("job"));
}

fn killed(world: &World, job: Uuid, step: &str) {
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "killed::other_program", "--ignored"])
        .env(ROOT, &world.host.root)
        .env(JOB, job.to_string())
        .env(STEP, step)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(!status.success());
}

fn world() -> World {
    let world = World::new();
    world.write("source/one/a/file", "first");
    world.write("source/two/b/file", "second");
    world
}

#[test]
fn a_restart_goes_on_from_each_step() {
    for step in ["copy", "place"] {
        let world = world();
        let job = world.approved(&["one/a", "two/b"]);
        killed(&world, job, step);
        assert_eq!(world.state(job), "interrupted", "{step}");
        world.host.launched.borrow_mut().clear();
        world.ask("recover", &json!({})).unwrap();
        assert_eq!(*world.host.launched.borrow(), [job]);
        world.run(job);
        assert_eq!(world.state(job), "done", "{step}");
        assert_eq!(world.shared(), ["a", "b"]);
        assert_eq!(world.read("shared/b/file"), "second");
        assert_eq!(world.holds(PASSWORD), NO_FILES);
    }
}

#[test]
fn a_killed_check_starts_again() {
    let world = world();
    let job = world.start(&["one/a", "two/b"]);
    killed(&world, job, "copy");
    world.ask("recover", &json!({})).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "ready");
}

#[test]
fn a_start_of_the_server_removes_what_ended_jobs_left() {
    let world = world();
    let job = world.approved(&["one/a", "two/b"]);
    world.on_attach(|time| {
        if time == 2 {
            Err(Error::NoSpace)
        } else {
            Ok(())
        }
    });
    world.run(job);
    assert_eq!(world.state(job), "failed");
    // As if each erase of the end was lost.
    let stray = Uuid::now_v7();
    for name in [
        format!("{job}.secret"),
        format!("{job}.pending"),
        format!("{stray}.secret"),
    ] {
        world.write(&format!("state/{name}"), PASSWORD);
    }
    world.write("state/notes.txt", "not ours");
    world.ask("recover", &json!({})).unwrap();
    assert!(
        world.holds(PASSWORD).is_empty(),
        "{:?}",
        world.holds(PASSWORD)
    );
    assert_eq!(world.read("state/notes.txt"), "not ours");
    assert_eq!(world.state(job), "failed", "the record stays");
}
