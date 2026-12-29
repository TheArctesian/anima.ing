use super::{DAY, NOW, SAME, Server, TODAY};
use crate::{
    Error,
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
    assert_eq!(server.folders.differences().unwrap(), SAME);
}

#[test]
fn a_nearly_full_drive_gets_no_new_point_and_loses_none() {
    let mut server = Server::new();
    let id = server.films();
    server.folders.daily(id, TODAY).unwrap();
    server.drive.free.set(20 * GIB);
    let answer = server.folders.daily(id, TODAY + DAY);
    assert!(matches!(answer, Err(Error::NoSpace(_))));
    assert_eq!(server.folders.record().folder(id).unwrap().points.len(), 1);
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
    assert!(matches!(add(), Err(Error::BadRequest(_))));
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
    let found = server.folders.differences().unwrap();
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
    assert_eq!(server.folders.differences().unwrap(), SAME);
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
