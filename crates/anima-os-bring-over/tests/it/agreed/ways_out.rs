//! Each job can go on or end, whatever happened to it.
use std::{cell::RefCell, fs, io::Read as _, path::PathBuf};

use anima_os_bring_over::{
    Error,
    engine::{again::Reading, names::Names},
};
use serde_json::json;
use uuid::Uuid;

use crate::world::{NO_FILES, NO_NAMES, PASSWORD, World, file_name, request};

type Asked = (PathBuf, Uuid, &'static str);

thread_local! {
    /// What a person asks for at the end of the file "z".
    static ASKS: RefCell<Option<Asked>> = const { RefCell::new(None) };
}

const ASKING: Reading = Reading {
    file: |file, buffer| {
        let count = file.read(buffer)?;
        if count == 0
            && file_name(&*file) == "z"
            && let Some((root, job, words)) = ASKS.take()
        {
            World::again(&root).change(words, job).unwrap();
        }
        Ok(count)
    },
    folder: |open| Names::of(open),
};

/// An approved copy of two folders.
fn world() -> (World, Uuid) {
    let mut world = World::new();
    world.reading = ASKING;
    world.write("source/share/v/a", "x");
    world.write("source/share/w/z", "x");
    let job = world.approved(&["share/v", "share/w"]);
    (world, job)
}

fn maintenance(world: &World, runs: bool) {
    *world.host.on_short_step.borrow_mut() = Box::new(move |_| {
        if runs {
            Err(Error::Busy("maintenance"))
        } else {
            Ok(())
        }
    });
}

/// Replace a word in the record, as another version of this program left it.
fn rewrite(world: &World, job: Uuid, from: &str, to: &str) {
    let path = format!("state/{job}.json");
    let text = world.read(&path);
    assert!(text.contains(from), "{text}");
    world.write(&path, text.replace(from, to));
}

/// A job that rests in the step that gives the names.
fn resting() -> (World, Uuid) {
    let (world, job) = world();
    world.change("pause", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "paused");
    let spots = json!([
        ["share/v", { "inside": null, "staged": "0", "name": "v" }],
        ["share/w", { "inside": null, "staged": "1", "name": "w" }],
    ]);
    for number in 0..2 {
        let staged = world.path(&format!("shared/.anima-bring-{job}/{number}"));
        fs::create_dir_all(staged).unwrap();
    }
    world.write(&format!("state/{job}.placing"), spots.to_string());
    rewrite(&world, job, r#""step":"copying""#, r#""step":"placing""#);
    (world, job)
}

#[test]
fn a_pause_after_the_last_file_does_not_stop_the_names() {
    let (world, job) = world();
    ASKS.set(Some((world.host.root.clone(), job, "pause")));
    let root = world.host.root.clone();
    *world.host.on_short_step.borrow_mut() = Box::new(move |time| {
        let wish = root.join(format!("state/{job}.pause"));
        assert!(time > 3 || !wish.exists());
        // Another one comes just before the record has the new step.
        fs::write(wish, "").unwrap();
        if time < 5 {
            Err(Error::Busy("maintenance"))
        } else {
            Ok(())
        }
    });
    world.run(job);
    assert_eq!(world.state(job), "done", "{}", world.job(job));
}

#[test]
fn a_job_that_rests_while_it_gives_the_names_comes_free() {
    let (world, job) = resting();
    assert_eq!(world.state(job), "paused", "the console offers to go on");
    world.change("resume", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done", "{}", world.job(job));

    let (world, job) = resting();
    world.host.launched.borrow_mut().clear();
    world.ask("recover", &json!({})).unwrap();
    assert_eq!(*world.host.launched.borrow(), [job]);
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_cancel_while_the_names_are_given_keeps_those_that_are_there() {
    let (world, job) = resting();
    fs::rename(
        world.path(&format!("shared/.anima-bring-{job}/0")),
        world.path("shared/v"),
    )
    .unwrap();
    world.change("cancel", job).unwrap();
    assert_eq!(world.job(job)["cancelling"], true);
    world.run(job);
    let found = world.job(job);
    assert_eq!(found["state"], "cancelled", "{found}");
    assert_eq!(
        (&found["placed"], &found["cancelling"]),
        (&json!(["share/v"]), &json!(false))
    );
    assert_eq!(world.shared(), ["v"]);
    assert_eq!(world.holds(PASSWORD), NO_FILES);

    // All of them are there.
    let (world, job) = resting();
    for (number, name) in ["v", "w"].iter().enumerate() {
        let staged = world.path(&format!("shared/.anima-bring-{job}/{number}"));
        fs::rename(staged, world.path("shared").join(name)).unwrap();
    }
    world.change("cancel", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_cancel_is_heard_while_the_names_wait_for_maintenance() {
    let (world, job) = world();
    let root = world.host.root.clone();
    *world.host.on_short_step.borrow_mut() = Box::new(move |time| {
        if time == 4 {
            World::again(&root).change("cancel", job).unwrap();
        }
        Err(Error::Busy("maintenance"))
    });
    world.run(job);
    assert_eq!(world.state(job), "cancelled", "{}", world.job(job));
    assert_eq!(world.shared(), NO_NAMES);
    maintenance(&world, false);
    world.change("dismiss", job).unwrap();
}

#[test]
fn a_damaged_list_of_names_ends_the_job() {
    for (words, end) in [("resume", "failed"), ("cancel", "cancelled")] {
        let (world, job) = resting();
        world.write(&format!("state/{job}.placing"), "{");
        world.change(words, job).unwrap();
        world.run(job);
        assert_eq!(world.state(job), end);
        assert_eq!(world.shared(), NO_NAMES);
        assert_eq!(world.holds(PASSWORD), NO_FILES);
    }
}

#[test]
fn a_cancel_shows_at_once_and_nothing_else_is_accepted() {
    let (world, copying) = world();
    world.change("pause", copying).unwrap();
    world.run(copying);
    let ready = world.ready(&["share/v"]);
    for job in [copying, ready] {
        assert_eq!(world.job(job)["cancelling"], false);
        world.change("cancel", job).unwrap();
        assert_eq!(world.job(job)["cancelling"], true);
        for words in ["approve", "resume", "pause"] {
            let refused = world.change(words, job).map_err(Error::code);
            assert_eq!(refused.err(), Some("not_ready"), "{words}");
        }
        world.run(job);
        let found = world.job(job);
        assert_eq!(
            (&found["state"], &found["cancelling"]),
            (&json!("cancelled"), &json!(false))
        );
    }
}

#[test]
fn a_pause_from_an_earlier_pass_does_not_stop_the_next_one() {
    let world = World::new();
    world.write("source/share/v/a", "x");
    let job = world.ready(&["share/v"]);
    world.write(&format!("state/{job}.pause"), "");
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}

#[test]
fn a_folder_at_its_limit_keeps_the_copy_for_a_larger_one() {
    let mut world = World::new();
    world.reading = ASKING;
    world.write("source/one/v/a", "x");
    world.write("source/two/w/z", "x");
    let job = world.approved(&["one/v", "two/w"]);
    world.on_attach(|time| {
        if time == 2 {
            Err(Error::FolderFull)
        } else {
            Ok(())
        }
    });
    world.host.free.set(Some(0));
    world.run(job);
    let found = world.job(job);
    assert_eq!(found["state"], "interrupted", "{found}");
    assert_eq!(found["error"]["code"], "no_space");
    assert_eq!(
        (&found["check"]["fits"], &found["check"]["freeBytes"]),
        (&json!(false), &json!(0))
    );
    assert!(
        world
            .path(&format!("shared/.anima-bring-{job}/0/a"))
            .exists()
    );
    assert_eq!(world.change("resume", job), Err(Error::NoSpace));

    world.host.free.set(Some(1 << 20));
    world.change("resume", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}

/// The files of a `start` that was killed before the journal had the job.
fn unborn(world: &World) -> Uuid {
    let request = request(&["share/v"]);
    let job = world.start_with(&request);
    let rows = world.holds(&job.to_string()).into_iter();
    let jobs = world.path("persist-jobs");
    for row in rows.filter(|path| path.starts_with(&jobs)) {
        fs::remove_file(row).unwrap();
    }
    world.write(&format!("state/{job}.pending"), PASSWORD);
    job
}

#[test]
fn a_start_that_was_killed_leaves_no_password() {
    let (world, other) = world();
    let secret = world.path(&format!("state/{other}.secret"));
    for next in ["status", "start", "recover"] {
        let job = unborn(&world);
        if next == "status" {
            // Another `start` runs now, and the files can be its own.
            let lock = fs::File::options()
                .write(true)
                .open(world.path("run/lock"))
                .unwrap();
            lock.lock().unwrap();
            world.ask("status", &json!({})).unwrap();
            assert_eq!(world.holds(PASSWORD).len(), 3);
        }
        if next == "start" {
            let refused = world.ask("start", &request(&["share/v"])).unwrap();
            let new = refused["job"].as_str().unwrap().parse().unwrap();
            world.change("cancel", new).unwrap();
        } else {
            world.ask(next, &json!({})).unwrap();
        }
        assert_eq!(
            world.holds(PASSWORD),
            std::slice::from_ref(&secret),
            "{next}"
        );
        assert!(!world.path(&format!("state/{job}.json")).exists());
    }
}
