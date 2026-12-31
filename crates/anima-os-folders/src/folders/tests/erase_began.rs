//! An erase that took something is never undone by half.
use super::{GIB, NOW, Server, TODAY, remove_file::large};
use crate::{Error, Request, answer::answer};
use serde_json::{Value, json};
use std::{fs, time::Duration};
use uuid::Uuid;

/// Films in Removed, too large for one request.
fn removed(server: &mut Server) -> Uuid {
    let id = server.films();
    let outside = server.place.path().join("outside");
    fs::create_dir(&outside).unwrap();
    large(server, &server.folders.files(id), &outside);
    server.folders.remove(id, "Films", NOW).unwrap();
    id
}

fn began(server: &mut Server) -> Value {
    let listed = answer(&mut server.folders, Request::List {}, None).unwrap();
    listed["folders"][0]["removed"]["eraseBegan"].clone()
}

fn stopped(server: &mut Server) -> Uuid {
    let id = removed(server);
    server.folders.erase_time = Duration::ZERO;
    let answer = server.folders.purge(id, "Films");
    assert!(matches!(answer, Err(Error::Unfinished)));
    server.restart();
    id
}

#[test]
fn a_partly_erased_folder_never_comes_back() {
    let mut server = Server::new();
    let id = removed(&mut server);
    assert_eq!(began(&mut server), json!(false));
    server.folders.undelete(id).unwrap();
    server.folders.remove(id, "Films", NOW).unwrap();
    server.folders.erase_time = Duration::ZERO;
    server.folders.purge(id, "Films").unwrap_err();
    server.restart();
    assert_eq!(began(&mut server), json!(true));
    assert_eq!(
        server.folders.undelete(id).unwrap_err().code(),
        "erase_began"
    );
    server.folders.purge(id, "Films").unwrap();
    assert_eq!(server.entries(), 0);
}

#[test]
fn nothing_is_erased_before_the_record_says_so() {
    let mut server = Server::new();
    let id = server.films();
    server.folders.remove(id, "Films", NOW).unwrap();
    let record = server.place.path().join("folders.json");
    fs::remove_file(&record).unwrap();
    fs::create_dir(&record).unwrap();
    server.folders.purge(id, "Films").unwrap_err();
    assert!(server.folders.files(id).join("a.mkv").exists());
}

#[test]
fn a_purge_that_is_refused_at_once_can_be_undone() {
    let mut server = Server::new();
    let id = server.films();
    server.folders.remove(id, "Films", NOW).unwrap();
    server.folders.purge(id, "films").unwrap_err();
    fs::create_dir(server.folders.directory(id).join("mine")).unwrap();
    server.folders.purge(id, "Films").unwrap_err();
    assert_eq!(began(&mut server), json!(false));
    server.folders.undelete(id).unwrap();
}

#[test]
fn the_start_ends_the_erases_that_began_and_no_other() {
    let mut server = Server::new();
    stopped(&mut server);
    let kept = server.films();
    server.folders.remove(kept, "Films", NOW).unwrap();
    server.folders.finish_erases();
    assert_eq!(server.entries(), 1);
    server.folders.undelete(kept).unwrap();
}

#[test]
fn a_new_folder_that_failed_and_could_not_be_erased_goes_later() {
    let mut server = Server::new();
    server.drive.fails.set("limit");
    server.drive.keeps.set(true);
    server.folders.create("Films".into(), GIB, NOW).unwrap_err();
    assert_eq!(began(&mut server), json!(true));
    server.drive.fails.set("");
    server.drive.keeps.set(false);
    server.restart();
    server.folders.finish_erases();
    assert_eq!(
        (server.entries(), server.folders.record().folders.len()),
        (0, 0)
    );
}

#[test]
fn the_daily_run_ends_an_erase_that_a_person_confirmed() {
    let mut server = Server::new();
    let id = stopped(&mut server);
    server.folders.daily(id, TODAY).unwrap();
    assert_eq!(server.entries(), 0);
}
