//! A name that is taken while the files get their names.
use std::fs;

use anima_os_bring_over::Error;
use serde_json::json;

use crate::world::World;

/// An application makes the folder "films" just before the last step for the first time.
fn world() -> World {
    let world = World::new();
    world.write("source/share/photos/a", "x");
    world.write("source/share/films/b", "yy");
    let root = world.host.root.clone();
    *world.host.on_short_step.borrow_mut() = Box::new(move |_| {
        let copied = root.join("shared").read_dir().unwrap().any(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            name.starts_with(".anima-bring-") && entry.path().join("1").exists()
        });
        if copied {
            let _ = fs::create_dir(root.join("shared/films"));
        }
        Ok(())
    });
    world
}

#[test]
fn a_taken_name_keeps_the_copy_and_asks_again() {
    let world = world();
    let job = world.approved(&["share/photos", "share/films"]);
    world.run(job);
    let found = world.job(job);
    assert_eq!(found["state"], "ready", "{found}");
    let left = json!([{ "path": "share/films", "code": "name_taken" }]);
    assert_eq!(
        (&found["check"]["left"], &found["placed"]),
        (&left, &json!([]))
    );
    let staged = format!("shared/.anima-bring-{job}/1/b");
    assert_eq!(world.read(&staged), "yy", "nothing is lost");

    // The person moves the other folder away and copies the rest.
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Ok(()));
    fs::remove_dir(world.path("shared/films")).unwrap();
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(
        world.state(job),
        "ready",
        "the check said that films do not come"
    );
    world.change("approve", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(world.shared(), ["films", "photos"]);
}

/// The first folder has its name when a power loss stops the program, and then the second name is
/// taken.
#[test]
fn the_job_says_what_is_in_the_folder_and_what_is_not() {
    let world = world();
    let job = world.approved(&["share/photos", "share/films"]);
    let root = world.host.root.clone();
    *world.host.on_short_step.borrow_mut() = Box::new(move |_| {
        let staged = root.join(format!("shared/.anima-bring-{job}/0"));
        if staged.exists() {
            fs::rename(staged, root.join("shared/photos")).unwrap();
            fs::create_dir(root.join("shared/films")).unwrap();
        }
        Ok(())
    });
    world.run(job);
    let found = world.job(job);
    assert_eq!(found["state"], "ready", "{found}");
    assert_eq!(found["placed"], json!(["share/photos"]));
    assert_eq!(found["done"], json!({ "files": 1, "bytes": 1 }));
    assert_eq!(found["changed"]["files"], 2);
    // The next check does not take the placed folder for a name of somebody else.
    let left = json!([{ "path": "share/films", "code": "name_taken" }]);
    assert_eq!(found["check"]["left"], left);

    // Before and now have the same sum when only the names in the folder changed.
    fs::remove_dir(world.path("shared/films")).unwrap();
    world.change("approve", job).unwrap();
    world.run(job);
    let found = world.job(job);
    assert_eq!(found["state"], "ready", "{found}");
    assert_eq!(found["done"], json!({ "files": 1, "bytes": 1 }));
    let before = json!({ "files": 1, "bytes": 1, "leftCount": 1 });
    assert_eq!(
        (&found["changed"], &found["check"]["files"]),
        (&before, &json!(1))
    );

    world.change("approve", job).unwrap();
    assert_eq!(world.job(job)["done"], json!(null));
    world.run(job);
    let found = world.job(job);
    assert_eq!(found["state"], "done", "{found}");
    assert_eq!(found["done"], json!({ "files": 2, "bytes": 3 }));
    assert_eq!(world.read("shared/films/b"), "yy");
    assert_eq!(world.shared(), ["films", "photos"]);
}

#[test]
fn a_cancel_keeps_what_has_its_name() {
    let world = world();
    let job = world.approved(&["share/photos", "share/films"]);
    let root = world.host.root.clone();
    *world.host.on_short_step.borrow_mut() = Box::new(move |_| {
        let staged = root.join(format!("shared/.anima-bring-{job}/0"));
        if staged.exists() {
            fs::rename(staged, root.join("shared/photos")).unwrap();
            fs::create_dir(root.join("shared/films")).unwrap();
        }
        Ok(())
    });
    world.run(job);
    world.change("cancel", job).unwrap();
    world.run(job);
    let found = world.job(job);
    assert_eq!(found["state"], "cancelled");
    assert_eq!(found["placed"], json!(["share/photos"]));
    assert_eq!(world.shared(), ["films", "photos"]);
    assert_eq!(world.read("shared/photos/a"), "x");
}

#[test]
fn an_error_that_a_person_can_end_does_not_erase_the_copy() {
    let world = World::new();
    world.write("source/share/photos/a", "x");
    let job = world.approved(&["share/photos"]);
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Err(Error::Busy("Another change.")));
    world.run(job);
    let state = (world.state(job), world.error(job));
    assert_eq!(state, ("interrupted".into(), "busy".into()));
    *world.host.on_short_step.borrow_mut() = Box::new(|_| Ok(()));
    world.change("resume", job).unwrap();
    world.run(job);
    assert_eq!(world.state(job), "done");
}
