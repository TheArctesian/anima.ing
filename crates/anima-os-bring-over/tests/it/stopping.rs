//! Lost networks, pauses, cancels and starts of the server.
use std::{cell::Cell, fs, rc::Rc};

use anima_os_bring_over::Error;
use serde_json::json;
use uuid::Uuid;

use crate::world::{NO_NAMES, World};

const BOTH: [&str; 2] = ["one/a", "two/b"];

fn world() -> World {
    let world = World::new();
    world.write("source/one/a/file", "first");
    world.write("source/two/b/file", "second");
    world
}

/// Ask for `words` when the copy opens the second share.
fn ask_in_the_middle(world: &World, words: &'static str, job: Uuid) {
    let root = world.host.root.clone();
    world.on_attach(move |time| {
        if time == 2 {
            World::again(&root).change(words, job)?;
        }
        Ok(())
    });
}

fn inode(world: &World, path: &str) -> u64 {
    use std::os::unix::fs::MetadataExt as _;
    fs::metadata(world.path(path)).unwrap().ino()
}

#[test]
fn a_network_that_comes_back_goes_on_with_the_rest() {
    let world = world();
    let job = world.approved(&BOTH);
    let staged = format!("shared/.anima-bring-{job}/0/file");
    let first = Rc::new(Cell::new(0));
    let (root, seen) = (world.host.root.clone(), Rc::clone(&first));
    world.on_attach(move |time| {
        if (2..5).contains(&time) {
            seen.set(inode(&World::again(&root), &staged));
            return Err(Error::NoAnswer);
        }
        Ok(())
    });
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(
        inode(&world, "shared/a/file"),
        first.get(),
        "it was copied once"
    );
    assert_eq!(world.read("shared/b/file"), "second");
}

#[test]
fn a_network_that_stays_away_interrupts_and_a_person_goes_on() {
    let world = world();
    let job = world.approved(&BOTH);
    let tries = Rc::new(Cell::new(0));
    let count = Rc::clone(&tries);
    world.on_attach(move |time| {
        count.set(time);
        if time > 1 {
            Err(Error::NoAnswer)
        } else {
            Ok(())
        }
    });
    world.run(job);
    assert_eq!(
        (&*world.state(job), &*world.error(job)),
        ("interrupted", "no_answer")
    );
    assert!((30..40).contains(&tries.get()), "{} tries", tries.get());
    assert_eq!(world.job(job)["done"]["files"], 1);
    assert_eq!(world.shared(), [format!(".anima-bring-{job}")]);
    assert_eq!(
        world.change("dismiss", job).unwrap_err().code(),
        "not_ready"
    );

    world.on_attach(|_| Ok(()));
    world.change("resume", job).unwrap();
    world.run(job);
    assert_eq!((&*world.state(job), &*world.error(job)), ("done", "none"));
    assert_eq!(world.shared(), ["a", "b"]);
}

#[test]
fn a_paused_copy_keeps_what_it_has() {
    let world = world();
    let job = world.approved(&BOTH);
    world.change("pause", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "paused");
    assert_eq!(world.shared(), [format!(".anima-bring-{job}")]);
    assert_eq!(world.change("pause", job).unwrap_err().code(), "not_ready");
    // A paused copy is not in the way of another one, and a start of the server leaves it.
    let other = world.approved(&["one"]);
    let launched = world.host.launched.borrow().len();
    world.ask("recover", &json!({})).unwrap();
    assert_eq!(world.host.launched.borrow()[launched..], [other]);
    assert_eq!(world.change("resume", job).unwrap_err().code(), "busy");
    world.run(other);

    world.change("resume", job).unwrap();
    assert_eq!(world.state(job), "copying");
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(world.shared(), ["a", "b", "one"]);
}

#[test]
fn a_cancel_removes_the_part_that_was_copied() {
    let world = world();
    let job = world.approved(&BOTH);
    ask_in_the_middle(&world, "cancel", job);
    world.run(job);
    let seen = world.job(job);
    assert_eq!(
        (&seen["state"], &seen["error"]),
        (&json!("cancelled"), &json!(null))
    );
    assert!(seen["endedAt"].is_u64());
    assert_eq!(world.shared(), NO_NAMES);
    assert_eq!(world.read("source/one/a/file"), "first");
}

#[test]
fn a_copy_that_waits_for_the_network_hears_a_cancel() {
    let world = world();
    let job = world.approved(&BOTH);
    let tries = Rc::new(Cell::new(0));
    let (root, count) = (world.host.root.clone(), Rc::clone(&tries));
    world.on_attach(move |time| {
        count.set(time);
        if time == 1 {
            return Ok(());
        }
        World::again(&root).change("cancel", job)?;
        Err(Error::NoAnswer)
    });
    world.run(job);
    assert_eq!((&*world.state(job), tries.get()), ("cancelled", 2));
    assert_eq!(world.shared(), NO_NAMES);
}

#[test]
fn a_job_can_be_cancelled_before_during_and_after_its_check() {
    let world = world();
    let queued = world.start(&BOTH);
    world.change("cancel", queued).unwrap();
    assert_eq!(world.state(queued), "cancelled");
    world.run(queued);
    assert_eq!(world.state(queued), "cancelled");

    let checking = world.start(&BOTH);
    ask_in_the_middle(&world, "cancel", checking);
    world.run(checking);
    // The wish came after the last look of the check, so the unit runs once more.
    world.run(checking);
    assert_eq!(world.state(checking), "cancelled");

    world.on_attach(|_| Ok(()));
    let ready = world.ready(&BOTH);
    world.change("cancel", ready).unwrap();
    assert_eq!(
        world.change("approve", ready).unwrap_err().code(),
        "not_ready"
    );
    world.run(ready);
    assert_eq!(world.state(ready), "cancelled");
    assert_eq!(world.shared(), NO_NAMES);
}

#[test]
fn a_cancel_after_a_pause_or_an_interruption_cleans_up_too() {
    let world = world();
    let paused = world.approved(&BOTH);
    world.change("pause", paused).unwrap();
    world.run(paused);
    world.change("cancel", paused).unwrap();
    world.run(paused);
    assert_eq!(world.state(paused), "cancelled");

    let gone = world.approved(&BOTH);
    world.on_attach(|time| {
        if time > 1 {
            Err(Error::SourceGone)
        } else {
            Ok(())
        }
    });
    world.run(gone);
    assert_eq!(world.state(gone), "interrupted");
    world.change("cancel", gone).unwrap();
    world.run(gone);
    assert_eq!(world.state(gone), "cancelled");
    assert_eq!(world.shared(), NO_NAMES);
}

#[test]
fn a_shared_folder_that_was_removed_ends_the_copy() {
    let world = world();
    let job = world.approved(&BOTH);
    world.host.removed.set(true);
    world.run(job);
    assert_eq!(
        (&*world.state(job), &*world.error(job)),
        ("failed", "not_found")
    );
}

#[test]
fn trouble_during_the_check_says_what_is_wrong() {
    let world = world();
    for error in [
        Error::SignInRefused,
        Error::OldProtocol,
        Error::NotFound("x"),
    ] {
        let job = world.start(&BOTH);
        world.on_attach(move |_| Err(error));
        world.run(job);
        assert_eq!(
            (&*world.state(job), &*world.error(job)),
            ("failed", error.code())
        );
    }
    // During the copy the work is not thrown away for it.
    world.on_attach(|_| Ok(()));
    let job = world.approved(&BOTH);
    world.on_attach(|time| {
        if time > 1 {
            Err(Error::SignInRefused)
        } else {
            Ok(())
        }
    });
    world.run(job);
    assert_eq!(
        (&*world.state(job), &*world.error(job)),
        ("interrupted", "sign_in_refused")
    );
}
