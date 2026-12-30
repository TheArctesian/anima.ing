use super::{Folder, Record, Right, Who};
use crate::Error;
use uuid::Uuid;

fn folder(name: &str) -> Folder {
    Folder {
        id: Uuid::now_v7(),
        name: name.into(),
        limit_bytes: 1,
        created_at: None,
        removed: None,
        shares_bytes: false,
        access: Vec::new(),
        points: Vec::new(),
        request_id: None,
    }
}

#[test]
fn a_damaged_or_newer_record_is_refused() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("folders.json");
    assert_eq!(Record::load(&path).unwrap(), Record::default());
    for text in ["{", r#"{"schema":2,"folders":[],"people":[]}"#] {
        std::fs::write(&path, text).unwrap();
        assert!(Record::load(&path).is_err(), "{text}");
    }
}

#[test]
fn a_saved_record_reads_back_the_same() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("folders.json");
    let mut record = Record::default();
    let films = folder("Films");
    let id = films.id;
    record.add(films).unwrap();
    let app = Who::App("jellyfin".into());
    record.set_access(id, app, Some(Right::Read)).unwrap();
    record.save(&path).unwrap();
    assert_eq!(Record::load(&path).unwrap(), record);
}

#[test]
fn names_that_a_share_cannot_have_are_refused() {
    let record = Record::default();
    let long = "a".repeat(65);
    let bad = ["", " Films", ".hidden", "a/b", "a\nb", "C$", "end.", &long];
    for name in bad {
        let answer = record.require_free_name(name, Uuid::nil());
        assert!(matches!(answer, Err(Error::BadRequest(_))), "{name}");
    }
    record
        .require_free_name("Família 2026", Uuid::nil())
        .unwrap();
}

#[test]
fn names_that_differ_only_by_case_are_one_name() {
    let mut record = Record::default();
    record.add(folder("Films")).unwrap();
    assert!(matches!(record.add(folder("films")), Err(Error::NameTaken)));
}

#[test]
fn access_is_replaced_removed_and_checked() {
    let mut record = Record::default();
    let films = folder("Films");
    let id = films.id;
    record.add(films).unwrap();
    let app = || Who::App("jellyfin".into());
    record.set_access(id, app(), Some(Right::Read)).unwrap();
    record.set_access(id, app(), Some(Right::Write)).unwrap();
    let access = &record.folder(id).unwrap().access;
    assert_eq!((access.len(), access[0].right), (1, Right::Write));
    record.set_access(id, app(), None).unwrap();
    assert!(!record.folder(id).unwrap().has_apps());

    let stranger = Who::Person("nobody".into());
    let answer = record.set_access(id, stranger, Some(Right::Read));
    assert!(matches!(answer, Err(Error::NotFound)));
    let path = Who::App("../etc".into());
    let answer = record.set_access(id, path, Some(Right::Read));
    assert!(matches!(answer, Err(Error::BadRequest(_))));
}

#[test]
fn a_record_from_before_the_temporary_points_is_read() {
    let text = r#"{"schema":1,"folders":[{"id":"0199a0b1-1111-7aaa-8bbb-000000000001","name":"Films",
        "limitBytes":1,"createdAt":null,"removed":null,"sharesBytes":false,"access":[],"points":[
        {"id":"0199a0b1-1111-7aaa-8bbb-000000000002","createdAt":1,"kind":"manual","complete":true},
        {"id":"0199a0b1-1111-7aaa-8bbb-000000000003","createdAt":1,"kind":"daily","complete":true}]}],
        "people":[]}"#;
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("folders.json");
    std::fs::write(&path, text).unwrap();
    let record = Record::load(&path).unwrap();
    assert_eq!(record.folders[0].kept_points().count(), 2);
}

#[test]
fn the_folder_after_the_last_one_is_too_many() {
    let mut record = Record::default();
    for number in 0..100 {
        record.add(folder(&format!("F{number}"))).unwrap();
    }
    assert_eq!(record.add(folder("G")).unwrap_err().code(), "too_many");
}
