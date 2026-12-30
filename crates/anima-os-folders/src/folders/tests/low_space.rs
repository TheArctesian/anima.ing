//! A drive that is nearly full: 200 GiB, 20 kept for the server, and room is made up to 25.
use super::{DAY, NOW, SAME, Server, TODAY};
use crate::{
    Request,
    answer::answer,
    folders::{PointOf, room::Step, trial::GIB},
    record::PointKind,
};
use serde_json::Value;
use std::fs;
use uuid::Uuid;

/// The day of the test. All points of the days before are old enough to go.
pub(super) const LAST: u64 = 10;

impl Server {
    pub(super) fn with_points(&mut self, name: &str, days: u64) -> (Uuid, Vec<Uuid>) {
        let id = self.folders.create(name.into(), GIB, NOW).unwrap();
        for day in 0..days {
            self.folders.daily(id, TODAY + day * DAY).unwrap();
        }
        (id, self.points(id))
    }

    pub(super) fn points(&self, id: Uuid) -> Vec<Uuid> {
        let points = &self.folders.record().folder(id).unwrap().points;
        // A point that goes now stays in the record until its delete is written.
        let points = points.iter().map(|point| point.id);
        points
            .filter(|point| self.folders.point_path(id, *point).exists())
            .collect()
    }

    /// Each of these points holds so much that nothing else holds.
    pub(super) fn hold(&self, folder: Uuid, points: &[Uuid], bytes: u64) {
        for point in points {
            let path = self.folders.point_path(folder, *point);
            self.drive.alone.borrow_mut().insert(path, bytes);
        }
    }

    pub(super) fn step(&mut self) -> Step {
        self.folders.make_room(TODAY + LAST * DAY).unwrap()
    }

    /// What a run does: ask until nothing more happens.
    pub(super) fn run(&mut self) -> usize {
        let mut removed = 0;
        for _ in 0..200 {
            match self.step() {
                Step::Removed => removed += 1,
                Step::Waiting => (),
                Step::Enough | Step::Kept => return removed,
            }
        }
        panic!("it never ends");
    }

    pub(super) fn told(&mut self, request: Request) -> Value {
        answer(&mut self.folders, request, None).unwrap()
    }

    pub(super) fn state(&mut self) -> Value {
        self.told(Request::List {})["room"]["state"].take()
    }
}

#[test]
fn the_oldest_points_go_until_enough_is_free() {
    let mut server = Server::new();
    let (a, of_a) = server.with_points("A", 3);
    let (b, of_b) = server.with_points("B", 3);
    server.hold(a, &of_a, 2 * GIB);
    server.hold(b, &of_b, 2 * GIB);

    server.drive.free.set(20 * GIB);
    assert_eq!(server.run(), 0, "the part of the server is still free");
    assert_eq!(server.state(), "enough");

    server.drive.free.set(20 * GIB - 1);
    // Two days of A and B are the oldest, and the third removal passes 25 GiB.
    assert_eq!(server.run(), 3);
    assert_eq!(server.points(a), of_a[2..]);
    assert_eq!(server.points(b), of_b[1..]);
    assert_eq!(server.state(), "enough");
    assert_eq!(server.folders.differences(), SAME);

    server.drive.free.set(21 * GIB);
    assert_eq!(server.run(), 0, "it does not start again at once");
}

#[test]
fn no_second_point_goes_before_the_drive_gave_the_space_back() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 4);
    server.hold(id, &points, 10 * GIB);
    server.drive.free.set(19 * GIB);
    server.drive.slow.set(3);
    assert_eq!(server.step(), Step::Removed);
    for _ in 0..3 {
        assert_eq!(server.step(), Step::Waiting);
        assert_eq!(server.points(id).len(), 3);
    }
    assert_eq!(server.step(), Step::Enough);
    assert_eq!(server.points(id), points[1..]);
}

#[test]
fn a_slow_drive_can_need_hours_for_one_point() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 4);
    server.drive.free.set(19 * GIB);
    server.drive.slow.set(2);
    assert_eq!(server.step(), Step::Removed);
    for hours in [0, 9] {
        let now = TODAY + LAST * DAY + hours * 3600;
        assert_eq!(server.folders.make_room(now).unwrap(), Step::Waiting);
    }
    assert_eq!(server.points(id), points[1..]);
}

#[test]
fn an_erase_that_still_gives_space_back_is_waited_for_but_not_for_ever() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 4);
    server.drive.free.set(19 * GIB);
    server.drive.others.borrow_mut().push(7);
    let now = TODAY + LAST * DAY;
    assert_eq!(server.folders.make_room(now).unwrap(), Step::Waiting);
    assert_eq!(server.folders.make_room(now + 3599).unwrap(), Step::Waiting);
    assert_eq!(server.points(id), points);
    let late = server.folders.make_room(now + 3600).unwrap();
    assert_eq!(late, Step::Removed);
}

#[test]
fn the_newest_point_a_point_of_a_person_and_a_point_of_a_copy_stay() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 2);
    let mut add = |kind| server.folders.add_point(id, kind, NOW).unwrap();
    let (mine, newest) = (add(PointKind::Manual), add(PointKind::Daily));
    let copy = PointOf {
        folder: id,
        point: Uuid::now_v7(),
    };
    server.folders.add_temporary_point(copy, NOW).unwrap();
    server.drive.free.set(GIB);
    assert_eq!(server.run(), 2);
    assert_eq!(server.points(id), [mine, newest, copy.point]);
    assert!(
        points
            .iter()
            .all(|point| !server.points(id).contains(point))
    );
    assert_eq!(server.state(), "no_more_points");
}

#[test]
fn points_that_do_not_help_are_kept() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    server.drive.free.set(10 * GIB);
    assert_eq!(server.run(), 3);
    assert_eq!(server.state(), "other_files");
    assert_eq!(server.run(), 0);
    server.restart();
    assert_eq!(server.run(), 0, "also after a restart");
    assert_eq!(server.points(id), points[3..]);

    // Someone made room, and later the drive is full again.
    server.drive.free.set(30 * GIB);
    server.run();
    assert_eq!(server.state(), "enough");
    server.hold(id, &points[3..], 20 * GIB);
    server.drive.free.set(10 * GIB);
    assert_eq!(server.run(), 1);
}

#[test]
fn points_are_tried_again_after_a_time_with_enough_space() {
    let mut server = Server::new();
    server.with_points("A", 7);
    for _ in 0..2 {
        server.drive.free.set(10 * GIB);
        assert_eq!(server.run(), 3);
        server.drive.free.set(30 * GIB);
        assert_eq!((server.run(), server.state()), (0, "enough".into()));
    }
}

#[test]
fn small_help_goes_on_and_other_writes_do_not_hide_it() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    server.hold(id, &points, GIB);
    server.drive.free.set(19 * GIB);
    for left in (1..7).rev() {
        assert_eq!(server.step(), Step::Removed);
        assert_eq!(server.points(id).len(), left);
        // Another program writes as much as the point gave back.
        server.drive.free.set(server.drive.free.get() - GIB);
    }
    assert_eq!(server.step(), Step::Kept);
    assert_eq!(server.state(), "no_more_points");
}

#[test]
fn unreliable_counts_leave_the_free_space_as_the_measure() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    server.hold(id, &points, GIB);
    server.drive.counts_alone.set(false);
    server.drive.used.set(None);
    server.drive.free.set(20 * GIB - 1);
    assert_eq!(server.run(), 6);
}

#[test]
fn a_large_deleted_file_comes_back_although_many_points_hold_it() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    let path = |server: &Server, point| server.folders.point_path(id, point);
    // Six points hold a file of 40 GiB, and only the last delete gives it back.
    for point in &points[..6] {
        let path = path(&server, *point);
        server.drive.holds.borrow_mut().insert(path, 40 * GIB);
    }
    server.drive.free.set(10 * GIB);
    for _ in 0..5 {
        assert_eq!(server.step(), Step::Removed);
    }
    server.hold(id, &points[5..6], 40 * GIB);
    assert_eq!(server.run(), 1);
    assert_eq!(server.state(), "enough");
}

#[test]
fn a_file_that_the_newest_point_holds_too_costs_no_other_point() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    for point in &points {
        let path = server.folders.point_path(id, *point);
        server.drive.holds.borrow_mut().insert(path, 40 * GIB);
    }
    server.drive.free.set(10 * GIB);
    assert_eq!((server.run(), server.state()), (3, "kept_points".into()));
    // The point of the next day does not hold it any more, so the old ones are worth it.
    server.folders.daily(id, TODAY + 7 * DAY).unwrap();
    let left = server.points(id);
    server.hold(id, &left[left.len() - 2..][..1], 40 * GIB);
    assert_eq!(
        (server.run(), server.state()),
        (left.len() - 1, "enough".into())
    );
}

#[test]
fn a_stop_at_each_step_of_a_removal_loses_no_other_point_and_no_fact() {
    // The last one leaves a record that the drive has no space for.
    let stops = ["clearing", "delete", "commit", "record"];
    for (step, power) in stops.map(|step| [(step, true), (step, false)]).concat() {
        let mut server = Server::new();
        let (id, points) = server.with_points("A", 3);
        server.hold(id, &points, 10 * GIB);
        server.drive.free.set(19 * GIB);
        let block = server.place.path().join("folders.pending");
        if step == "record" {
            fs::create_dir(&block).unwrap();
        }
        server.drive.fails.set(step);
        let mut looks = (0..3).map(|_| server.folders.make_room(TODAY + LAST * DAY));
        let stopped = looks.any(|look| look.is_err());
        // What fails after the delete is only asked for again.
        assert_eq!(stopped, ["clearing", "delete"].contains(&step), "{step}");
        server.drive.fails.set("");
        if step == "record" {
            fs::remove_dir(&block).unwrap();
        }
        if power {
            // It also undoes a delete that was not committed.
            server.drive.power_loss();
        }
        server.restart();
        server.run();
        assert_eq!(server.points(id), points[1..], "{step} {power}");
        assert_eq!(server.folders.differences(), SAME, "{step} {power}");
        let daily = server.told(Request::Show { id })["daily"].take();
        assert_eq!(daily["removedForSpace"], 1, "{step} {power}");
    }
}

#[test]
fn a_folder_whose_erase_began_is_left_to_the_erase() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 3);
    server.folders.remove(id, "A", NOW).unwrap();
    server.drive.keeps.set(true);
    server.folders.purge(id, "A").unwrap_err();
    server.drive.keeps.set(false);
    server.drive.free.set(GIB);
    assert_eq!((server.run(), server.points(id)), (0, points));
    server.folders.purge(id, "A").unwrap();
}

#[test]
fn notes_that_cannot_be_written_do_not_stop_the_removal() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 3);
    let notes = server.place.path().join("daily.json");
    fs::remove_file(&notes).unwrap();
    fs::create_dir(&notes).unwrap();
    server.hold(id, &points, 10 * GIB);
    server.drive.free.set(19 * GIB);
    assert_eq!((server.run(), server.points(id)), (1, points[1..].to_vec()));
}

#[test]
fn a_folder_with_few_points_is_not_tried_again_and_again() {
    let mut server = Server::new();
    let (id, _) = server.with_points("A", 3);
    server.drive.free.set(10 * GIB);
    assert_eq!((server.run(), server.state()), (2, "no_more_points".into()));
    // Not low, and not enough: new points come, and the state stays.
    server.drive.free.set(22 * GIB);
    for day in 3..8 {
        server.folders.daily(id, TODAY + day * DAY).unwrap();
    }
    assert_eq!(server.points(id).len(), 6);
    server.drive.free.set(10 * GIB);
    assert_eq!((server.run(), server.state()), (1, "other_files".into()));
}
