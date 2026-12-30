use super::{DAY, NOW, SAME, Server, TODAY, remove_file::large};
use crate::{
    Error, Request,
    answer::answer,
    folders::{differences::Difference, trial::GIB},
    record::PointKind,
};
use std::{fs, os::unix::fs::symlink, path::PathBuf, time::Duration};
use uuid::Uuid;

#[test]
fn only_a_removed_and_confirmed_folder_is_erased() {
    let mut server = Server::new();
    let id = server.films();
    server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    assert!(matches!(
        server.folders.purge(id, "Films"),
        Err(Error::InUse(_))
    ));
    server.folders.remove(id, "Films", NOW).unwrap();
    assert!(matches!(
        server.folders.purge(id, "Film"),
        Err(Error::NotConfirmed)
    ));
    server.folders.purge(id, "Films").unwrap();
    assert_eq!(server.entries(), 0);
}

/// Films in Removed, with one restore point.
fn removed(server: &mut Server) -> Uuid {
    let id = server.films();
    server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    server.folders.remove(id, "Films", NOW).unwrap();
    id
}

fn is_there(server: &Server, id: Uuid) -> bool {
    server.folders.record().folder(id).is_ok()
}

#[test]
fn a_removed_folder_stays_for_thirty_days() {
    let mut server = Server::new();
    let id = removed(&mut server);
    let kept = server.folders.create("B".into(), GIB, NOW).unwrap();
    for day in 0..31 {
        server.folders.daily(id, TODAY + day * DAY).unwrap();
        server.folders.daily(id, TODAY + day * DAY + 60).unwrap();
        assert!(is_there(&server, id), "{day}");
    }
    server.folders.daily(id, TODAY + 31 * DAY).unwrap();
    assert!(!is_there(&server, id) && is_there(&server, kept));
}

#[test]
fn a_wrong_date_does_not_end_the_thirty_days() {
    let mut server = Server::new();
    let id = removed(&mut server);
    server.folders.daily(id, TODAY).unwrap();
    server.folders.daily(id, TODAY + 20_000 * DAY).unwrap();
    for day in 1..31 {
        server.folders.daily(id, TODAY + day * DAY).unwrap();
        assert!(is_there(&server, id), "{day}");
    }
}

#[test]
fn without_a_date_no_day_is_counted() {
    let mut server = Server::new();
    let id = removed(&mut server);
    let answer = answer(&mut server.folders, Request::Daily { id }, None);
    assert!(matches!(answer, Err(Error::Clock)));
    server.folders.daily(id, TODAY).unwrap();
    let removed = &server.folders.record().folder(id).unwrap().removed;
    assert_eq!(removed.as_ref().unwrap().days, 0);
}

#[test]
fn a_folder_removed_with_no_date_is_counted_too() {
    let mut server = Server::new();
    let id = server.films();
    server.folders.remove(id, "Films", None).unwrap();
    for day in 0..=31 {
        assert!(is_there(&server, id));
        server.folders.daily(id, TODAY + day * DAY).unwrap();
    }
    assert!(!is_there(&server, id));
}

#[test]
fn an_erased_folder_does_not_come_back_after_a_power_loss() {
    let mut server = Server::new();
    let id = removed(&mut server);
    server.folders.purge(id, "Films").unwrap();
    server.drive.power_loss();
    server.restart();
    assert_eq!(server.folders.differences(), SAME);

    // When the drive cannot promise that, the folder stays in the record.
    let id = removed(&mut server);
    server.drive.fails.set("commit");
    server.folders.purge(id, "Films").unwrap_err();
    server.drive.power_loss();
    server.restart();
    assert!(is_there(&server, id) && server.folders.files(id).exists());
}

/// Volumes with hostile names, one inside another and one very deep, and a link to files outside.
fn hostile(server: &Server, files: &std::path::Path) -> PathBuf {
    let outside = server.place.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("keep"), "keep").unwrap();
    server.drive.nest(&outside.join("volume"));
    symlink(&outside, files.join("link")).unwrap();
    let first = files.join("-r\nID 5 gen 1 top level 5 path x");
    server.drive.nest(&first);
    fs::create_dir(first.join("in")).unwrap();
    server.drive.nest(&first.join("in/second"));
    symlink(&outside, first.join("in/second/link")).unwrap();
    server.drive.lock(&first);
    server.drive.lock(files);
    let deep = (0..1000).fold(files.to_owned(), |path, _| path.join("d"));
    fs::create_dir_all(&deep).unwrap();
    server.drive.nest(&deep.join("third"));
    outside
}

#[test]
fn volumes_inside_a_folder_are_erased_with_it_and_nothing_outside() {
    let mut server = Server::new();
    let id = server.films();
    let outside = hostile(&server, &server.folders.files(id));
    server.folders.remove(id, "Films", NOW).unwrap();
    server.folders.purge(id, "Films").unwrap();
    assert_eq!(server.entries(), 0);
    assert!(outside.join("keep").exists() && outside.join("volume").exists());
}

#[test]
fn deep_volumes_in_a_folder_are_erased_in_one_request() {
    let mut server = Server::new();
    let id = server.films();
    let outside = server.place.path().join("outside");
    fs::create_dir(&outside).unwrap();
    large(&server, &server.folders.files(id), &outside);
    server.folders.remove(id, "Films", NOW).unwrap();
    server.folders.purge(id, "Films").unwrap();
    assert_eq!(server.entries(), 0);
}

#[test]
fn a_volume_that_cannot_come_out_stops_the_erase_before_any_loss() {
    for step in ["nested", "move", "delete"] {
        let mut server = Server::new();
        let id = removed(&mut server);
        let files = server.folders.files(id);
        server.drive.nest(&files.join("made by an app"));
        server.drive.fails.set(step);
        server.folders.purge(id, "Films").unwrap_err();
        let point = server.folders.record().folder(id).unwrap().points[0].id;
        assert!(files.join("a.mkv").exists(), "{step}");
        server.drive.fails.set("");
        let found = server.folders.differences();
        assert_eq!(found, [Difference::NestedVolumes { folder: id }]);
        assert!(server.folders.point_path(id, point).exists(), "{step}");
    }
}

#[test]
fn a_folder_that_a_power_loss_left_only_in_the_record_can_go() {
    let mut server = Server::new();
    let id = server.films();
    fs::remove_dir_all(server.folders.directory(id)).unwrap();
    server.folders.remove(id, "Films", NOW).unwrap();
    server.folders.purge(id, "Films").unwrap();
    assert_eq!(server.folders.differences(), SAME);
    assert!(server.folders.record().folder(id).is_err());
}

#[test]
fn a_purge_that_has_no_more_time_keeps_the_folder_in_removed_and_goes_on_later() {
    let mut server = Server::new();
    let id = server.films();
    for _ in 0..3 {
        server
            .folders
            .add_point(id, PointKind::Manual, NOW)
            .unwrap();
    }
    let outside = server.place.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("keep"), "keep").unwrap();
    large(&server, &server.folders.files(id), &outside);
    server.folders.remove(id, "Films", NOW).unwrap();
    let mut requests = 0;
    loop {
        if requests % 50 == 0 {
            server.restart();
            assert_eq!(server.folders.settle(), SAME);
        }
        server.folders.erase_time = Duration::ZERO;
        match server.folders.purge(id, "Films") {
            Err(Error::Unfinished) => (),
            answer => break answer.unwrap(),
        }
        assert!(server.folders.record().removed(id).is_ok());
        requests += 1;
        assert!(requests < 5000);
    }
    assert!(requests > 100, "{requests}");
    assert_eq!(server.entries(), 0);
    assert!(outside.join("keep").exists());
}
