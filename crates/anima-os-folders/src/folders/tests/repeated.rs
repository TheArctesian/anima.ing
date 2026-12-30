//! A request that a person sends again, because its answer was lost.
use super::{GIB, NOW, Server};
use crate::{Error, answer::answer, record::PointKind};
use serde_json::{Value, json};
use std::fs;
use uuid::Uuid;

fn ask(server: &mut Server, request: &Value) -> Result<Value, Error> {
    let request = serde_json::from_value(request.clone()).unwrap();
    answer(&mut server.folders, request, NOW)
}

#[test]
fn a_repeated_create_answers_with_the_folder_that_it_made() {
    let mut server = Server::new();
    let create = |request: Uuid| json!({ "action": "create", "name": "Films", "limitBytes": GIB, "requestId": request });
    let first = create(Uuid::now_v7());
    let made = ask(&mut server, &first).unwrap();
    server.restart();
    assert_eq!(ask(&mut server, &first).unwrap(), made);
    assert_eq!(server.entries(), 1);
    let other = ask(&mut server, &create(Uuid::now_v7()));
    assert_eq!(other.unwrap_err().code(), "name_taken");
    let plain = json!({ "action": "create", "name": "Films", "limitBytes": GIB });
    assert_eq!(ask(&mut server, &plain).unwrap_err().code(), "name_taken");
}

#[test]
fn a_repeated_restore_answers_with_the_folder_that_it_made() {
    let mut server = Server::new();
    let id = server.films();
    let point = server
        .folders
        .add_point(id, PointKind::Manual, NOW)
        .unwrap();
    let restore = json!({ "action": "restore-point", "id": id, "point": point, "name": "Old", "requestId": Uuid::now_v7() });
    let made = ask(&mut server, &restore).unwrap();
    server.folders.remove_point(id, point, "Films").unwrap();
    assert_eq!(ask(&mut server, &restore).unwrap(), made);
    assert_eq!(server.entries(), 2);
}

#[test]
fn a_folder_that_a_stop_left_without_files_is_not_an_answer() {
    let mut server = Server::new();
    let create = json!({ "action": "create", "name": "Films", "limitBytes": GIB, "requestId": Uuid::now_v7() });
    let made = ask(&mut server, &create).unwrap();
    let id = serde_json::from_value(made["id"].clone()).unwrap();
    fs::remove_dir_all(server.folders.directory(id)).unwrap();
    assert_eq!(ask(&mut server, &create).unwrap_err().code(), "missing");
}
