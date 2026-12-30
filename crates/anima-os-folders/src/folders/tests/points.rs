use super::{DAY, NOW, SAME, Server, TODAY};
use crate::{
    Error, Request,
    answer::answer,
    folders::{PointOf, differences::Difference, trial::GIB},
    record::{Access, Point, PointKind, Right, Who},
};
use std::fs;

#[test]
fn a_restore_makes_a_private_folder_beside_the_present_files() {
    let mut server = Server::new();
    let id = server.films();
    let app = Who::App("jellyfin".into());
    server
        .folders
        .set_access(id, app, Some(Right::Write))
        .unwrap();
    let point = server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    fs::write(server.folders.files(id).join("a.mkv"), "two").unwrap();

    let new = server
        .folders
        .restore_point(PointOf { folder: id, point }, "Old films".into(), NOW);
    let new = server.folders.files(new.unwrap());
    let read = |files: &std::path::Path| fs::read_to_string(files.join("a.mkv")).unwrap();
    assert_eq!(
        (read(&new), read(&server.folders.files(id))),
        ("one".into(), "two".into())
    );
    let record = server.folders.record();
    assert_eq!(record.folders[1].access, [] as [Access; 0]);
    let writable = server.drive.writable.borrow();
    assert!(writable[&new] && !writable[&server.folders.point_path(id, point)]);
    assert_eq!(server.drive.limits.borrow()[&new], 10 * GIB);
}

#[test]
fn a_day_makes_one_point_and_keeps_nine() {
    let mut server = Server::new();
    let id = server.films();
    for day in 0..60 {
        server.folders.daily(id, TODAY + day * DAY).unwrap();
        server.folders.daily(id, TODAY + day * DAY + 60).unwrap();
    }
    let points = &server.folders.record().folder(id).unwrap().points;
    assert!((9..=10).contains(&points.len()), "{}", points.len());
    assert_eq!(server.folders.differences(), SAME);
}

#[test]
fn a_failed_point_is_not_in_the_record() {
    let mut server = Server::new();
    let id = server.films();
    server.drive.fails.set("snapshot");
    server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap_err();
    assert_eq!(
        server.folders.record().folder(id).unwrap().points,
        [] as [Point; 0]
    );
}

#[test]
fn a_folder_with_no_files_is_not_put_back_or_restored() {
    let mut server = Server::new();
    let id = server.films();
    let point = server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    fs::remove_dir_all(server.folders.point_path(id, point)).unwrap();
    let answer = server
        .folders
        .restore_point(PointOf { folder: id, point }, "B".into(), NOW);
    assert!(matches!(answer, Err(Error::Missing)));
    server.folders.remove(id, "Films", NOW).unwrap();
    fs::remove_dir_all(server.folders.files(id)).unwrap();
    assert!(matches!(server.folders.undelete(id), Err(Error::Missing)));
}

#[test]
fn a_person_removes_a_point_by_the_name_of_its_folder() {
    let mut server = Server::new();
    let id = server.films();
    let mut add = || server.folders.add_point(id, PointKind::Manual, NOW);
    let points: Vec<_> = (0..20).map(|_| add().unwrap()).collect();
    assert!(matches!(add(), Err(Error::TooMany(_))));
    let answer = server.folders.remove_point(id, points[0], "films");
    assert!(matches!(answer, Err(Error::NotConfirmed)));
    server.folders.remove_point(id, points[0], "Films").unwrap();
    assert!(!server.folders.point_path(id, points[0]).exists());
    assert_eq!(server.folders.record().folder(id).unwrap().points.len(), 19);
}

#[test]
fn a_point_is_refused_when_new_versions_of_the_files_would_take_the_reserve() {
    let mut server = Server::new();
    // 200 GiB drive: a folder of 100 GiB with 90 used, 100 free and 20 kept for the server.
    server.drive.free.set(190 * GIB);
    let id = server
        .folders
        .create("Films".into(), 100 * GIB, NOW)
        .unwrap();
    server.drive.used.set(Some(90 * GIB));
    server.drive.free.set(100 * GIB);
    let answer = server.folders.add_point(id, PointKind::Manual, NOW);
    assert!(matches!(answer, Err(Error::NoSpace(_))));

    server.drive.free.set(120 * GIB);
    server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    // The files can now take 100 GiB more, so nothing is left to promise.
    let answer = server.folders.create("B".into(), GIB, NOW);
    assert!(matches!(answer, Err(Error::NoSpace(_))));
}

#[test]
fn a_point_that_leaves_a_nested_volume_out_says_so() {
    let mut server = Server::new();
    let id = server.films();
    let whole = server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    server
        .drive
        .nest(&server.folders.files(id).join("made by an app"));
    let part = server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    let folder = server.folders.record().folder(id).unwrap();
    assert!(folder.point(whole).unwrap().complete);
    assert!(!folder.point(part).unwrap().complete);
    let found = server.folders.differences();
    assert_eq!(found, [Difference::NestedVolumes { folder: id }]);
}

#[test]
fn a_deleted_point_does_not_come_back_after_a_power_loss() {
    let mut server = Server::new();
    let id = server.films();
    let point = server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    server.folders.remove_point(id, point, "Films").unwrap();
    server.drive.power_loss();
    server.restart();
    assert_eq!(server.folders.differences(), SAME);
}

#[test]
fn a_restore_leaves_both_folders_their_whole_limit_in_the_promise() {
    let mut server = Server::new();
    let id = server.films();
    let folder = id;
    let point = server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    let from = PointOf { folder, point };
    let new = server.folders.restore_point(from, "B".into(), NOW).unwrap();
    server.folders.remove_point(id, point, "Films").unwrap();
    for id in [id, new] {
        let folder = server.folders.record().folder(id).unwrap();
        assert_eq!(folder.promised(Some(9 * GIB)), 10 * GIB);
    }
}

/// The point of a copy that runs now.
fn temporary(server: &mut Server, folder: uuid::Uuid) -> Result<PointOf, Error> {
    let point = uuid::Uuid::now_v7();
    let new = PointOf { folder, point };
    let complete = server.folders.add_temporary_point(new, NOW)?;
    assert!(complete);
    Ok(new)
}

#[test]
fn a_point_goes_also_when_its_folder_is_in_removed() {
    let mut server = Server::new();
    let id = server.films();
    let new = temporary(&mut server, id).unwrap();
    server.folders.remove(id, "Films", NOW).unwrap();
    server.folders.remove_point(id, new.point, "Films").unwrap();
    assert!(!server.folders.point_path(id, new.point).exists());
    // To ask again gives "not there", which counts as done.
    let answer = server.folders.remove_point(id, new.point, "Films");
    assert!(matches!(answer, Err(Error::NotFound)));
    assert!(
        temporary(&mut server, id).is_err(),
        "nothing new in Removed"
    );
}

#[test]
fn a_copy_of_a_large_folder_needs_little_space() {
    let mut server = Server::new();
    // 200 GiB drive: 100 used of a limit of 150, 100 free and 20 kept for the server.
    server.drive.free.set(200 * GIB);
    let id = server
        .folders
        .create("Films".into(), 150 * GIB, NOW)
        .unwrap();
    server.drive.used.set(Some(100 * GIB));
    server.drive.free.set(100 * GIB);
    let answer = server.folders.add_point(id, PointKind::Manual, NOW);
    assert!(matches!(answer, Err(Error::NoSpace(_))));
    temporary(&mut server, id).unwrap();
    // It also takes no room from other folders.
    server.folders.create("B".into(), GIB, NOW).unwrap();
    server.drive.free.set(19 * GIB);
    let answer = temporary(&mut server, id);
    assert!(matches!(answer, Err(Error::NoSpace(_))));
}

#[test]
fn a_person_never_meets_the_point_of_a_copy() {
    let mut server = Server::new();
    let id = server.films();
    for _ in 0..20 {
        server
            .folders
            .add_point(id, PointKind::Manual, NOW)
            .unwrap();
    }
    let new = temporary(&mut server, id).unwrap();
    let again = server.folders.add_temporary_point(new, NOW);
    assert!(matches!(again, Err(Error::BadRequest(_))));
    let mut list = |request| crate::answer::answer(&mut server.folders, request, NOW).unwrap();
    let shown = list(crate::Request::ListPoints { id });
    assert_eq!(shown["points"].as_array().unwrap().len(), 20);
    let restored = server.folders.restore_point(new, "B".into(), NOW);
    assert!(matches!(restored, Err(Error::NotFound)));
    let during = server.folders.daily(id, TODAY);
    assert!(matches!(during, Err(Error::Copying)));
    for day in 1..=7 {
        // A run can ask again on the same day.
        for _ in 0..3 {
            server.folders.daily(id, TODAY + day * DAY).unwrap();
        }
        assert!(server.folders.point_path(id, new.point).exists());
    }
    // A backup that still runs can read it, however long it takes.
    server.drive.backs_up.set(true);
    server.folders.daily(id, TODAY + 8 * DAY).unwrap();
    assert!(server.folders.point_path(id, new.point).exists());
    // The backup program lost it, so nothing else would ever free its space.
    server.drive.backs_up.set(false);
    server.folders.daily(id, TODAY + 9 * DAY).unwrap();
    assert!(!server.folders.point_path(id, new.point).exists());
    let kept = server.folders.record().folder(id).unwrap().kept_points();
    assert_eq!(kept.count(), 20 + 8, "no point of a person went");
}

#[test]
fn a_folder_tells_the_time_of_its_newest_point() {
    let mut server = Server::new();
    let id = server.films();
    let told = |server: &mut Server| {
        let shown = answer(&mut server.folders, Request::Show { id }, None).unwrap();
        let listed = answer(&mut server.folders, Request::List {}, None).unwrap();
        assert_eq!(shown["lastPointAt"], listed["folders"][0]["lastPointAt"]);
        shown["lastPointAt"].clone()
    };
    temporary(&mut server, id).unwrap();
    assert_eq!(told(&mut server), serde_json::Value::Null);
    for (made, time) in [(TODAY, NOW), (TODAY + DAY, Some(TODAY + DAY))] {
        server
            .folders
            .add_point(id, PointKind::Daily, time)
            .unwrap();
        temporary(&mut server, id).unwrap();
        assert_eq!(told(&mut server), made);
    }
    // Made before a time server set the clock.
    server
        .folders
        .add_point(id, PointKind::Manual, None)
        .unwrap();
    assert_eq!(told(&mut server), serde_json::Value::Null);
}
