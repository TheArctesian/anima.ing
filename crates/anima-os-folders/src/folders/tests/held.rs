//! Which bytes a removal can give back. A wrong yes loses points for nothing.
use super::{DAY, NOW, Server, TODAY};
use crate::{
    folders::{PointOf, room::Step, trial::GIB},
    record::PointKind,
};
use uuid::Uuid;

impl Server {
    /// Each of these points holds so much, and others can hold the same.
    fn share(&self, folder: Uuid, points: &[Uuid], bytes: u64) {
        for point in points {
            let path = self.folders.point_path(folder, *point);
            self.drive.holds.borrow_mut().insert(path, bytes);
        }
    }
}

#[test]
fn a_file_in_a_point_of_a_person_costs_no_more_than_three_daily_points() {
    let mut server = Server::new();
    let id = server.folders.create("A".into(), 50 * GIB, NOW).unwrap();
    server.folders.daily(id, TODAY).unwrap();
    let mine = server.folders.add_point(id, PointKind::Manual, NOW);
    for day in 1..8 {
        server.folders.daily(id, TODAY + day * DAY).unwrap();
    }
    let points = server.points(id);
    server.share(id, &points[..points.len() - 1], 40 * GIB);
    server.drive.free.set(10 * GIB);
    assert_eq!((server.run(), server.state()), (3, "kept_points".into()));
    assert!(server.points(id).contains(&mine.unwrap()));
}

#[test]
fn a_file_in_a_restored_folder_costs_no_more_than_three_daily_points() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    server.share(id, &points[..6], 40 * GIB);
    let from = PointOf {
        folder: id,
        point: points[0],
    };
    let old = server.folders.restore_point(from, "Old".into(), NOW);
    server.drive.free.set(10 * GIB);
    assert_eq!((server.run(), server.state()), (3, "other_files".into()));

    // What the drive counts for one point alone is sure also here.
    server.hold(id, &points[3..4], 15 * GIB);
    assert_eq!((server.run(), server.state()), (1, "enough".into()));
    server.folders.record().folder(old.unwrap()).unwrap();
}

#[test]
fn files_that_stay_beside_a_deleted_one_do_not_hide_it() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    // 60 GiB stay for ever, and a film of 40 GiB went before the last two points.
    server.drive.used.set(Some(60 * GIB));
    server.share(id, &points[..5], 100 * GIB);
    server.drive.free.set(10 * GIB);
    for _ in 0..4 {
        assert_eq!(server.step(), Step::Removed);
    }
    server.hold(id, &points[4..5], 40 * GIB);
    assert_eq!((server.run(), server.state()), (1, "enough".into()));
}

#[test]
fn what_each_point_holds_alone_is_enough_to_go_on() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    server.drive.free.set(10 * GIB);
    assert_eq!((server.run(), server.state()), (3, "other_files".into()));
    // A small part of the missing 15 GiB each, and more than a tenth together.
    server.hold(id, &points[3..], GIB);
    assert_eq!((server.run(), server.state()), (3, "no_more_points".into()));
}

#[test]
fn a_count_that_is_missing_promises_nothing() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    server.share(id, &points[..6], 40 * GIB);
    server.drive.used.set(None);
    server.drive.free.set(10 * GIB);
    assert_eq!(server.run(), 3);
}

#[test]
fn one_look_reads_all_counts_once() {
    let mut server = Server::new();
    for name in ["A", "B", "C"] {
        server.with_points(name, 7);
    }
    server.drive.free.set(10 * GIB);
    assert_eq!(server.run(), 3);
    let before = server.drive.looks.get();
    assert_eq!(server.step(), Step::Kept);
    assert_eq!(server.drive.looks.get(), before + 1);
}
