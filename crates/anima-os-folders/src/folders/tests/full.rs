//! A drive with no free byte, where also the record cannot be written.
use super::{DAY, SAME, Server, TODAY, low_space::LAST};
use crate::{
    Error,
    folders::{room::Step, trial::GIB},
};
use std::{fs, path::PathBuf};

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
