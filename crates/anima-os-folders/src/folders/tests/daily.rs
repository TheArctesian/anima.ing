//! The daily work of a folder, with low space, a copy or a stop, and what a person sees of it.
use super::{DAY, NOW, SAME, Server, TODAY, low_space::LAST};
use crate::{
    Error, Request,
    answer::answer,
    folders::{PointOf, room::Step, trial::GIB},
    record::notes::Why,
};
use serde_json::{Value, json};
use std::fs;
use uuid::Uuid;

#[test]
fn a_day_with_low_space_puts_the_new_point_in_the_place_of_the_oldest() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 2);
    let empty = server.folders.create("B".into(), GIB, NOW).unwrap();
    server.drive.free.set(10 * GIB);
    server.folders.daily(id, TODAY + LAST * DAY).unwrap();
    let now = server.points(id);
    assert_eq!((now.len(), now[0]), (2, points[1]));
    assert!(!server.folders.point_path(id, points[0]).exists());
    server.step();
    let daily = server.told(Request::Show { id })["daily"].take();
    assert_eq!(daily["removedForSpace"], 1);

    // With no point to replace, a new one could only take space.
    let answer = server.folders.daily(empty, TODAY);
    assert!(matches!(answer, Err(Error::NoSpace(_))));
    assert_eq!(server.points(empty), [] as [Uuid; 0]);
    server.drive.free.set(20 * GIB);
    server.folders.daily(empty, TODAY).unwrap();
    assert_eq!(server.points(empty).len(), 1);
}

#[test]
fn a_day_with_low_space_waits_for_the_point_that_goes_now() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 3);
    server.drive.free.set(10 * GIB);
    server.drive.slow.set(1);
    assert_eq!(server.step(), Step::Removed);
    let answer = server.folders.daily(id, TODAY + LAST * DAY);
    assert!(matches!(answer, Err(Error::Busy)));
    assert_eq!(server.points(id), points[1..]);
    server.folders.daily(id, TODAY + LAST * DAY).unwrap();
}

#[test]
fn a_copy_keeps_its_folder_from_the_daily_work() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 3);
    let now = TODAY + LAST * DAY;
    let part = server.folders.files(id).join(".anima-bring-1");
    fs::create_dir(&part).unwrap();
    server.drive.brings_over.set(true);
    server.drive.free.set(10 * GIB);
    assert!(matches!(server.folders.daily(id, now), Err(Error::Copying)));
    assert_eq!((server.run(), server.points(id)), (0, points.clone()));
    // A copy that was interrupted leaves the same files, and nothing runs.
    server.drive.brings_over.set(false);
    assert_eq!(server.run(), 2);

    fs::remove_dir(part).unwrap();
    server.drive.brings_over.set(true);
    server.folders.daily(id, now).unwrap();
}

#[test]
fn daily_points_take_no_room_from_a_new_folder() {
    let mut server = Server::new();
    let id = server.folders.create("A".into(), 70 * GIB, NOW).unwrap();
    server.drive.used.set(Some(60 * GIB));
    server.drive.free.set(40 * GIB);
    server.folders.daily(id, TODAY).unwrap();
    // 10 GiB are left of the limit of A, and 20 stay for the server.
    server.drive.used.set(None);
    server
        .drive
        .holds
        .borrow_mut()
        .insert(server.folders.files(id), 60 * GIB);
    server.folders.create("B".into(), 10 * GIB, NOW).unwrap();
    let answer = server.folders.create("C".into(), GIB, NOW);
    assert!(matches!(answer, Err(Error::NoSpace(_))));
}

#[test]
fn a_daily_point_that_a_stop_left_only_in_the_record_does_not_count() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 3);
    // The newest is in the record, and the stop came before its snapshot.
    fs::remove_dir_all(server.folders.point_path(id, points[2])).unwrap();
    server.restart();
    server.drive.free.set(GIB);
    assert_eq!(server.run(), 1);
    assert_eq!(server.points(id), [points[1]]);

    server.drive.free.set(100 * GIB);
    fs::remove_dir_all(server.folders.point_path(id, points[1])).unwrap();
    server.folders.daily(id, TODAY + DAY).unwrap();
    assert_eq!(server.points(id).len(), 1, "the day gets its point");
    assert_eq!(server.folders.differences(), SAME);
}

#[test]
fn a_folder_that_is_away_keeps_its_points_in_the_record() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 3);
    let (directory, away) = (
        server.folders.directory(id),
        server.place.path().join("away"),
    );
    fs::rename(&directory, &away).unwrap();
    server.step();
    let kept = &server.folders.record().folder(id).unwrap().points;
    assert_eq!(kept.len(), points.len());
    fs::rename(&away, &directory).unwrap();
    assert_eq!(server.folders.differences(), SAME);
}

#[test]
fn a_folder_tells_what_happened_to_its_points() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 3);
    let daily = |server: &mut Server| server.told(Request::Show { id })["daily"].take();
    let last = TODAY + 2 * DAY;
    let nothing =
        json!({ "lastAt": last, "missed": null, "removedForSpace": 0, "removedForSpaceAt": null });
    assert_eq!(daily(&mut server), nothing);

    let now = TODAY + LAST * DAY;
    server.told(Request::NoteMissed {
        id,
        code: Why::ClockNotSet,
    });
    let missed = json!({ "code": "clock_not_set", "at": null });
    assert_eq!(daily(&mut server)["missed"], missed);
    server.hold(id, &points, 10 * GIB);
    server.drive.free.set(19 * GIB);
    server.run();
    server.restart();
    let told = daily(&mut server);
    assert_eq!(
        (&told["removedForSpace"], &told["removedForSpaceAt"]),
        (&json!(1), &json!(now))
    );

    server.folders.daily(id, now).unwrap();
    let told = daily(&mut server);
    assert_eq!(
        (&told["missed"], &told["lastAt"]),
        (&Value::Null, &json!(now))
    );
    let room = server.told(Request::List {})["room"].take();
    let expected = json!({ "state": "enough", "since": now, "freeBytes": 29 * GIB,
        "lowBelowBytes": 20 * GIB, "enoughAboveBytes": 25 * GIB });
    assert_eq!(room, expected);
}

#[test]
fn nothing_is_removed_by_a_clock_that_no_time_server_set() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 3);
    server.drive.free.set(GIB);
    let refused = answer(&mut server.folders, Request::MakeRoom {}, None);
    assert_eq!(refused.unwrap_err().code(), "clock_not_set");
    assert_eq!(server.points(id), points);
}

#[test]
fn an_erased_folder_leaves_no_notes() {
    let mut server = Server::new();
    let (id, _) = server.with_points("A", 1);
    let (other, _) = server.with_points("B", 1);
    let known = |server: &Server| -> Vec<_> {
        let notes = server.folders.facts().notes;
        notes.folders.keys().copied().collect()
    };
    assert_eq!(known(&server), [id, other]);
    server.folders.remove(id, "A", NOW).unwrap();
    server.folders.purge(id, "A").unwrap();
    server.folders.daily(other, TODAY).unwrap();
    assert_eq!(known(&server), [other]);
}

#[test]
fn a_day_with_low_space_keeps_what_a_person_can_still_miss() {
    let mut server = Server::new();
    let id = server.films();
    server.folders.daily(id, TODAY).unwrap();
    server.drive.free.set(10 * GIB);
    fs::remove_file(server.folders.files(id).join("a.mkv")).unwrap();
    let point = server.points(id);
    for hours in [24, 47] {
        let answer = server.folders.daily(id, TODAY + hours * 3600);
        assert!(matches!(answer, Err(Error::NoSpace(_))), "{hours}");
        assert_eq!(server.points(id), point);
    }
    server.folders.daily(id, TODAY + 2 * DAY).unwrap();
    assert_ne!(server.points(id), point);
}

#[test]
fn a_drive_full_of_other_files_keeps_the_old_points_and_gets_no_new_one() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 7);
    server.drive.free.set(10 * GIB);
    assert_eq!((server.run(), server.state()), (3, "other_files".into()));
    let answer = server.folders.daily(id, TODAY + LAST * DAY);
    assert!(matches!(answer, Err(Error::NoSpace(_))));
    assert_eq!(server.points(id), points[3..]);

    // The person deletes a film. It is still in the newest point, so a new one helps now.
    for point in &points[3..] {
        let path = server.folders.point_path(id, *point);
        server.drive.holds.borrow_mut().insert(path, 40 * GIB);
    }
    assert_eq!((server.run(), server.state()), (0, "kept_points".into()));
    server.folders.daily(id, TODAY + LAST * DAY).unwrap();
    assert_eq!(server.points(id)[..3], points[4..]);
}

#[test]
fn a_clock_that_was_ahead_costs_no_point_of_a_right_day() {
    let mut server = Server::new();
    let id = server.folders.create("A".into(), GIB, NOW).unwrap();
    for day in 30..60 {
        server.folders.daily(id, TODAY + day * DAY).unwrap();
    }
    let ahead = server.points(id);
    for day in 0..40 {
        server.folders.daily(id, TODAY + day * DAY).unwrap();
        let right = |point: &&Uuid| !ahead.contains(point);
        let made = server.points(id).iter().filter(right).count();
        assert!(made as u64 >= (day + 1).min(7), "day {day}: {made}");
    }
}

#[test]
fn a_jump_of_the_clock_takes_no_point_from_a_copy() {
    let mut server = Server::new();
    let (id, _) = server.with_points("A", 1);
    let point = Uuid::now_v7();
    let copy = PointOf { folder: id, point };
    server.folders.add_temporary_point(copy, NOW).unwrap();
    for day in [3650, 0, 3651, 1] {
        let _ = server.folders.daily(id, TODAY + day * DAY);
        assert!(server.points(id).contains(&point), "{day}");
    }
}

#[test]
fn a_question_that_failed_is_not_an_answer_about_copies() {
    let mut server = Server::new();
    let (id, points) = server.with_points("A", 3);
    fs::create_dir(server.folders.files(id).join(".anima-bring-1")).unwrap();
    server.drive.fails.set("runs");
    server.drive.free.set(GIB);
    let now = TODAY + LAST * DAY;
    server.folders.make_room(now).unwrap_err();
    server.folders.daily(id, now).unwrap_err();
    assert_eq!(server.points(id), points);
}

#[test]
fn a_replaced_point_counts_as_one_that_was_tried() {
    let mut server = Server::new();
    let (id, _) = server.with_points("A", 3);
    server.drive.free.set(10 * GIB);
    assert_eq!((server.run(), server.state()), (2, "no_more_points".into()));
    let now = TODAY + LAST * DAY;
    server.folders.daily(id, now).unwrap();
    assert_eq!((server.run(), server.state()), (0, "other_files".into()));
    let later = server.folders.daily(id, now + 3 * DAY);
    assert!(matches!(later, Err(Error::NoSpace(_))));
}
