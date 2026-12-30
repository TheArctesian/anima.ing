//! Jobs whose records nobody can read any more.
use std::fs;

use serde_json::json;
use uuid::Uuid;

use crate::world::{NO_FILES, NO_NAMES, PASSWORD, World};

fn paused() -> (World, Uuid) {
    let world = World::new();
    world.write("source/one/a/file", "first");
    let job = world.approved(&["one/a"]);
    world.change("pause", job).unwrap();
    world.run(job);
    assert_eq!(world.shared(), [format!(".anima-bring-{job}")]);
    (world, job)
}

fn unreadable(world: &World) -> u64 {
    let status = world.ask("status", &json!({})).unwrap();
    status["unreadable"].as_u64().unwrap()
}

/// The record of the job in the journal.
fn row(world: &World, job: Uuid) -> String {
    let all = world.holds(&job.to_string()).into_iter();
    let folder = world.path("persist-jobs");
    let mut rows = all.filter(|path| path.starts_with(&folder));
    let row = rows.next().unwrap();
    row.strip_prefix(&world.host.root)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned()
}

fn require_gone(world: &World, job: Uuid) {
    assert_eq!(unreadable(world), 0);
    assert_eq!(world.holds(PASSWORD), NO_FILES);
    assert_eq!(world.shared(), NO_NAMES);
    assert_eq!(world.state(job), "none");
}

#[test]
fn a_job_with_a_damaged_record_is_counted_and_can_be_dismissed() {
    let (world, job) = paused();
    assert_eq!(unreadable(&world), 0);
    world.write(&format!("state/{job}.json"), "{");
    assert_eq!((unreadable(&world), &*world.state(job)), (1, "none"));
    world.change("dismiss", job).unwrap();
    require_gone(&world, job);
    assert_eq!(fs::read_dir(world.path("state")).unwrap().count(), 0);
    assert_eq!(world.change("dismiss", job).map(drop), Ok(()));
    let unknown = world.change("dismiss", Uuid::now_v7()).unwrap_err();
    assert_eq!(unknown.code(), "not_found");
}

#[test]
fn a_damaged_row_of_the_journal_is_the_same_for_a_person() {
    let (world, job) = paused();
    let path = row(&world, job);
    let text = world.read(&path);
    fs::write(world.path(&path), &text[..text.len() / 2]).unwrap();
    assert_eq!((unreadable(&world), &*world.state(job)), (1, "none"));
    world.change("dismiss", job).unwrap();
    require_gone(&world, job);
}

#[test]
fn a_start_of_the_server_keeps_a_damaged_job_for_the_person() {
    let (world, job) = paused();
    world.write(&format!("state/{job}.json"), "{");
    world.ask("recover", &json!({})).unwrap();
    assert_eq!(unreadable(&world), 1);
    assert_eq!(world.holds(PASSWORD), NO_FILES, "nothing can use it");
    // The dismiss stopped before it could remove the rest.
    world.change("dismiss", job).unwrap();
    world.write(&format!("state/{job}.json"), "{");
    world.ask("recover", &json!({})).unwrap();
    assert!(!world.path(&format!("state/{job}.json")).exists());
    require_gone(&world, job);
}

#[test]
fn the_private_folder_of_another_job_stays() {
    let (world, job) = paused();
    let other = world.approved(&["one/a"]);
    world.change("pause", other).unwrap();
    world.run(other);
    world.write(&format!("state/{job}.json"), "{");
    world.change("dismiss", job).unwrap();
    assert_eq!(world.shared(), [format!(".anima-bring-{other}")]);
    assert_eq!(world.state(other), "paused");
}
