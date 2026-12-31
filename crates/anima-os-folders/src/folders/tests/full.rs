//! A drive with no free byte, where also the record cannot be written, and one that writes slowly.
use super::{DAY, SAME, Server, TODAY, low_space::LAST};
use crate::{
    Error, Request,
    folders::{PointOf, room::Step, trial::GIB},
};
use serde_json::Value;
use std::{fs, path::PathBuf};
use uuid::Uuid;

const NOON: u64 = TODAY + LAST * DAY;

impl Server {
    fn spare(&self) -> PathBuf {
        self.place.path().join("spare")
    }

    /// No byte is free. Something in the place of the new record refuses each write of it.
    fn fill(&self) -> PathBuf {
        self.drive.free.set(0);
        let block = self.place.path().join("folders.pending");
        fs::create_dir(&block).unwrap();
        block
    }

    /// The points in `list`, `show` and `list-points`.
    fn shown_points(&mut self, id: Uuid) -> [u64; 3] {
        let count = |folder: &Value| folder["points"].as_u64().unwrap();
        let listed = self.told(Request::ListPoints { id });
        [
            count(&self.told(Request::List {})["folders"][0]),
            count(&self.told(Request::Show { id })),
            listed["points"].as_array().unwrap().len() as u64,
        ]
    }
}

#[test]
fn room_is_made_also_when_the_record_cannot_be_written() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    server.hold(id, &points[2..3], 40 * GIB);
    let block = server.fill();
    assert_eq!(server.run(), 3);
    assert_eq!(server.drive.free.get(), 40 * GIB);
    assert_eq!(server.points(id), points[3..]);

    // The next look writes what was only in memory.
    fs::remove_dir(block).unwrap();
    assert_eq!(server.step(), Step::Enough);
    server.restart();
    assert_eq!(server.points(id), points[3..]);
    assert_eq!(server.folders.differences(), SAME);
}

#[test]
fn a_point_that_a_person_removes_goes_also_from_a_full_drive() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 2);
    server.fill();
    server.folders.remove_point(id, points[0], "A").unwrap();
    assert_eq!(server.points(id), points[1..]);
}

#[test]
fn the_spare_space_lets_a_new_point_take_the_place_of_the_only_one() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 1);
    assert_eq!(server.step(), Step::Enough);
    assert_eq!(fs::metadata(server.spare()).unwrap().len(), 16 << 20);
    server.hold(id, &points, 40 * GIB);
    let block = server.fill();
    *server.drive.full.borrow_mut() = Some((server.spare(), block));

    assert_eq!(server.step(), Step::Kept);
    server.folders.daily(id, NOON).unwrap();
    assert_eq!(server.points(id).len(), 1);
    assert_ne!(server.points(id), points);
    assert!(!server.spare().exists());
    assert_eq!(server.step(), Step::Enough);
    assert_eq!(server.drive.free.get(), 40 * GIB);
    assert!(
        server.spare().exists(),
        "it is held again for the next time"
    );
}

#[test]
fn the_spare_space_is_not_held_while_space_is_low() {
    let mut server = Server::new();
    let (id, _) = server.with_points("A", 1);
    server.drive.free.set(10 * GIB);
    assert_eq!(server.step(), Step::Kept);
    assert!(!server.spare().exists());
    server.fill();
    let refused = server.folders.daily(id, NOON);
    assert!(matches!(refused, Err(Error::Io(_))));
}

#[test]
fn a_drive_that_writes_slowly_keeps_nobody_waiting() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 4);
    server.hold(id, &points, 10 * GIB);
    server.drive.free.set(19 * GIB);
    assert_eq!(server.step(), Step::Removed);
    server.drive.writes.set(2);
    for _ in 0..2 {
        assert_eq!(server.step(), Step::Waiting);
    }
    // A write that fails is asked for again.
    server.drive.fails.set("flush");
    assert_eq!(server.step(), Step::Waiting);
    server.drive.fails.set("");
    assert_eq!((server.run(), server.state()), (0, "enough".into()));
    assert_eq!(server.points(id), points[1..]);
}

#[test]
fn a_look_that_removed_nothing_writes_nothing_to_the_drive() {
    let mut server = Server::new();
    server.with_points("A", 7);
    server.drive.free.set(10 * GIB);
    assert_eq!(server.run(), 3);
    let before = server.drive.flushes.get();
    assert_eq!(server.step(), Step::Kept);
    assert_eq!(server.drive.flushes.get(), before);
}

#[test]
fn a_delete_that_a_power_loss_undoes_leaves_no_point_that_nobody_knows() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 4);
    let (other, _) = server.with_points("B", 1);
    server.drive.free.set(19 * GIB);
    assert_eq!(server.step(), Step::Removed);
    server.drive.free.set(100 * GIB);
    // Another request writes the record before the drive wrote the delete.
    server.folders.daily(other, NOON).unwrap();
    server.drive.power_loss();
    server.restart();
    assert_eq!(server.folders.differences(), SAME);
    assert_eq!(server.points(id), points);
}

#[test]
fn a_deleted_point_is_not_shown_while_the_drive_still_writes() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 4);
    server.hold(id, &points, 10 * GIB);
    server.drive.free.set(19 * GIB);
    // The server chose the point, and the drive refuses the delete.
    server.drive.fails.set("delete");
    server.folders.make_room(NOON).unwrap_err();
    assert_eq!(server.shown_points(id), [4; 3]);

    server.drive.fails.set("");
    assert_eq!(server.step(), Step::Removed);
    server.drive.writes.set(1);
    assert_eq!(server.step(), Step::Waiting);
    assert_eq!(server.shown_points(id), [3; 3]);
    assert_eq!(server.folders.differences(), SAME);
    let point = points[0];
    let from = PointOf { folder: id, point };
    let restored = server.folders.restore_point(from, "Old".into(), None);
    assert!(matches!(restored, Err(Error::NotFound)));

    server.drive.power_loss();
    server.restart();
    assert_eq!(server.shown_points(id), [4; 3]);
}
