mod daily;
mod erase;
mod erase_began;
mod files;
mod full;
mod held;
mod low_space;
mod points;
mod remove_file;
mod repeated;
mod restore;

use super::{
    Folders, Shown,
    differences::Difference,
    trial::{GIB, Trial},
};
use crate::{
    Error,
    record::{PointKind, Right, Who},
    request::Kind,
};
use std::fs;
use tempfile::TempDir;
use uuid::Uuid;

const TODAY: u64 = 1_800_000_000;
const NOW: Option<u64> = Some(TODAY);
const DAY: u64 = 86_400;
const SAME: [Difference; 0] = [];

fn shown(kind: Kind, name: &str) -> Shown<'_> {
    Shown { kind, name }
}

struct Server {
    place: TempDir,
    drive: Trial,
    folders: Folders<Trial>,
}

impl Server {
    fn new() -> Self {
        let place = tempfile::tempdir().unwrap();
        fs::create_dir(place.path().join("folders")).unwrap();
        let drive = Trial::new();
        let folders = Self::open(&place, &drive);
        Self {
            place,
            drive,
            folders,
        }
    }

    fn open(place: &TempDir, drive: &Trial) -> Folders<Trial> {
        let root = place.path().join("folders");
        Folders::open(&root, &place.path().join("folders.json"), drive.clone()).unwrap()
    }

    /// What a server that lost power reads when it starts.
    fn restart(&mut self) {
        self.folders = Self::open(&self.place, &self.drive);
    }

    fn films(&mut self) -> Uuid {
        let id = self.folders.create("Films".into(), 10 * GIB, NOW).unwrap();
        fs::write(self.folders.files(id).join("a.mkv"), "one").unwrap();
        id
    }

    fn entries(&self) -> usize {
        let root = self.place.path().join("folders");
        fs::read_dir(root).unwrap().count()
    }
}

#[test]
fn a_new_folder_has_its_limit_and_survives_a_restart() {
    let mut server = Server::new();
    let id = server.films();
    let files = server.folders.files(id);
    assert_eq!(server.drive.limits.borrow()[&files], 10 * GIB);
    server.restart();
    assert_eq!(server.folders.record().folder(id).unwrap().name, "Films");
    assert_eq!(server.folders.differences(), SAME);
}

#[test]
fn a_failed_step_leaves_nothing_behind() {
    for step in ["create", "limit", "share", "enclose"] {
        let mut server = Server::new();
        server.drive.fails.set(step);
        let answer = server.folders.create("Films".into(), GIB, NOW);
        assert!(matches!(answer, Err(Error::Storage(_))), "{step}");
        server.restart();
        assert!(server.folders.record().folders.is_empty(), "{step}");
        assert_eq!(server.entries(), 0, "{step}");
    }
}

#[test]
fn folders_cannot_promise_the_space_of_the_server() {
    let mut server = Server::new();
    // 100 GiB free, 20 GiB kept for the server.
    server.folders.create("A".into(), 50 * GIB, NOW).unwrap();
    let answer = server.folders.create("B".into(), 31 * GIB, NOW);
    assert!(matches!(answer, Err(Error::NoSpace(_))));
    let id = server.folders.create("B".into(), 30 * GIB, NOW).unwrap();
    let answer = server.folders.set_limit(id, 31 * GIB);
    assert!(matches!(answer, Err(Error::NoSpace(_))));
    assert_eq!(
        server.folders.record().folder(id).unwrap().limit_bytes,
        30 * GIB
    );
}

#[test]
fn a_limit_cannot_go_below_the_files() {
    let mut server = Server::new();
    let id = server.films();
    server.drive.used.set(Some(5 * GIB));
    let answer = server.folders.set_limit(id, 4 * GIB);
    assert_eq!(answer.unwrap_err().code(), "limit_below_use");
    server.folders.set_limit(id, 6 * GIB).unwrap();
    assert_eq!(
        server.drive.limits.borrow()[&server.folders.files(id)],
        6 * GIB
    );
}

#[test]
fn removing_needs_the_name_and_no_application() {
    let mut server = Server::new();
    let id = server.films();
    let answer = server.folders.remove(id, "films", NOW);
    assert!(matches!(answer, Err(Error::NotConfirmed)));
    let app = || Who::App("jellyfin".into());
    server
        .folders
        .set_access(id, app(), Some(Right::Read))
        .unwrap();
    let answer = server.folders.remove(id, "Films", NOW);
    assert!(matches!(answer, Err(Error::InUse(_))));
    server.folders.set_access(id, app(), None).unwrap();
    server.folders.remove(id, "Films", NOW).unwrap();
    let directory = server.folders.directory(id);
    assert!(!server.drive.open.borrow()[&directory]);
    assert!(server.folders.files(id).join("a.mkv").exists());

    server.folders.undelete(id).unwrap();
    assert!(server.drive.open.borrow()[&directory]);
}

#[test]
fn a_folder_does_not_come_back_over_a_new_one_with_its_name() {
    let mut server = Server::new();
    let id = server.films();
    server.folders.remove(id, "Films", NOW).unwrap();
    server.folders.create("films".into(), GIB, NOW).unwrap();
    assert!(matches!(server.folders.undelete(id), Err(Error::NameTaken)));
}

#[test]
fn differences_are_reported_and_an_unknown_subvolume_stays() {
    let mut server = Server::new();
    let id = server.films();
    let point = server.folders.add_point(id, PointKind::Daily, NOW).unwrap();
    fs::remove_dir_all(server.folders.point_path(id, point)).unwrap();
    let stranger = server.folders.points_directory(id).join("mine");
    fs::create_dir(&stranger).unwrap();
    let unknown = server.place.path().join("folders/unknown");
    fs::create_dir(&unknown).unwrap();
    server.restart();
    let expected = [
        Difference::UnknownFolder {
            name: "unknown".into(),
        },
        Difference::MissingPoint { folder: id, point },
        Difference::UnknownEntry {
            folder: id,
            name: "mine".into(),
        },
    ];
    assert_eq!(server.folders.differences(), expected);

    server.folders.remove(id, "Films", NOW).unwrap();
    let answer = server.folders.purge(id, "Films");
    assert!(matches!(answer, Err(Error::InUse(_))));
    assert!(stranger.exists() && unknown.exists() && server.folders.files(id).exists());
}

#[test]
fn a_stop_between_the_steps_of_a_change_is_settled_at_the_start() {
    let mut server = Server::new();
    let id = server.films();
    let files = server.folders.files(id);
    server.drive.fails.set("limit");
    server.folders.set_limit(id, 20 * GIB).unwrap_err();
    server.drive.fails.set("enclose");
    server.folders.remove(id, "Films", NOW).unwrap_err();
    let unsettled = server.folders.settle();
    assert_eq!(unsettled, [Difference::NotSettled { folder: id }]);

    server.drive.fails.set("");
    server.restart();
    assert_eq!(server.folders.settle(), SAME);
    assert_eq!(server.drive.limits.borrow()[&files], 20 * GIB);
    assert!(!server.drive.open.borrow()[&server.folders.directory(id)]);
}

#[test]
fn one_folder_that_does_not_answer_is_reported_and_holds_back_no_other() {
    let mut server = Server::new();
    let id = server.films();
    server.folders.create("B".into(), GIB, NOW).unwrap();
    // A link to itself gives an error for each look at it.
    let files = server.folders.files(id);
    fs::remove_dir_all(&files).unwrap();
    std::os::unix::fs::symlink(&files, &files).unwrap();
    server.drive.limits.borrow_mut().clear();
    assert_eq!(
        server.folders.settle(),
        [Difference::NotSettled { folder: id }]
    );
    assert_eq!(server.drive.limits.borrow().len(), 1);
    let folder = Some(id);
    assert_eq!(
        server.folders.differences(),
        [Difference::NotRead { folder }]
    );
}

#[test]
fn wrong_counts_of_the_drive_are_a_difference() {
    let server = Server::new();
    server.drive.counts_right.set(false);
    let found = server.folders.differences();
    assert_eq!(found, [Difference::WrongCounts {}]);
    let written = serde_json::to_value(found).unwrap();
    assert_eq!(written, serde_json::json!([{ "kind": "wrong-counts" }]));
}
