use std::fs;

use serde_json::json;
use uuid::Uuid;

use super::{Action, Change, Record, SLOTS, password::Password};
use crate::Error;

fn password(text: &str) -> Password {
    serde_json::from_value(json!(text)).unwrap()
}

fn with_people(count: usize) -> Record {
    let mut record = Record::default();
    for number in 0..count {
        let key = password("correct horse").key("Person").unwrap();
        record
            .add(format!("Person {number}"), key, Vec::new())
            .unwrap();
    }
    record
}

#[test]
fn a_weak_password_is_refused() {
    for text in [
        "",
        "eleven char",
        &"a".repeat(129),
        "twelve chars\n",
        "a\0bcdefghijklm",
    ] {
        assert!(matches!(
            password(text).key("Anna"),
            Err(Error::BadPassword)
        ));
    }
    assert!(password("éèéèàùçôéèîû").key("Anna").is_ok());
}

#[test]
fn a_password_that_is_guessed_first_is_refused() {
    for text in [
        "password1234",
        "Password!2026",
        "123456789012",
        "098765432109",
        "abcdefghijkl",
        "aabbccddeeff",
        "aaaaaaaaaaaa",
        "abababababab",
        "7a7aa7z7zza7",
        "horse7horse7",
        "qwertyuiop12",
        "Zoë-O'Neil-2026",
        "zoëzoëzoë 1987",
        "O'Neil password",
        "monkey dragon 7",
    ] {
        let refused = password(text).key("Zoë O'Neil");
        assert!(matches!(refused, Err(Error::WeakPassword)), "{text}");
    }
    for text in [
        "correct horse",
        "zoë likes green tea",
        "482019375624",
        "another password",
        "kV9#mm2!xTq0",
        "小明喜欢吃苹果和香蕉也喝茶",
    ] {
        assert!(password(text).key("Zoë O'Neil").is_ok(), "{text}");
    }
}

#[test]
fn a_password_and_its_key_are_not_in_a_debug_text() {
    let secret = password("correct horse");
    let key = secret.key("Anna").unwrap();
    let text = format!("{secret:?} {key:?}");
    assert_eq!(text, "Password(hidden) Key(hidden)");
    let person = format!("{:?}", with_people(1));
    assert!(!person.contains(key.text().as_str()), "{person}");
}

#[test]
fn each_person_has_an_account_and_there_are_32() {
    let mut record = with_people(32);
    let mut slots: Vec<_> = record.people.iter().map(|person| person.slot).collect();
    slots.sort_unstable();
    assert_eq!(slots, SLOTS.collect::<Vec<_>>());
    let key = record.people[0].key.clone();
    let refused = record.add("One more".into(), key.clone(), Vec::new());
    assert!(matches!(refused, Err(Error::TooMany)));
    record.people.remove(4);
    let new = record.add("One more".into(), key, Vec::new()).unwrap();
    assert_eq!(record.person(new).unwrap().slot, 5);
}

#[test]
fn a_name_belongs_to_one_person_whatever_its_capital_letters() {
    let mut record = with_people(1);
    let key = record.people[0].key.clone();
    let same = record.add("PERSON 0".into(), key.clone(), Vec::new());
    assert!(matches!(same, Err(Error::NameTaken)));
    let hostile = record.add("a\n[global]".into(), key, Vec::new());
    assert!(matches!(hostile, Err(Error::BadName)));
}

#[test]
fn a_damaged_record_is_never_an_empty_one() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("people.json");
    assert_eq!(Record::load(&path).unwrap(), Record::default());
    let record = with_people(2);
    record.save(&path).unwrap();
    assert_eq!(Record::load(&path).unwrap(), record);
    let text = fs::read_to_string(&path).unwrap();
    for damaged in [
        text[..text.len() - 1].to_owned(),
        text.replace("\"schema\":1", "\"schema\":2"),
        text.replace("\"slot\":2", "\"slot\":1"),
        text.replace("\"slot\":2", "\"slot\":33"),
        text.replace("Person 1", "Person\\n1"),
    ] {
        assert_ne!(damaged, text);
        fs::write(&path, damaged).unwrap();
        assert!(matches!(Record::load(&path), Err(Error::Damaged)));
    }
}

#[test]
fn only_the_newest_changes_are_kept() {
    let mut record = Record::default();
    let change = |request_id| Change {
        request_id,
        action: Action::SetNetwork,
        person: None,
    };
    let first = Uuid::now_v7();
    record.note(change(first));
    assert!(record.done(change(first)).unwrap().is_some());
    let other = Change {
        action: Action::AddPerson,
        ..change(first)
    };
    assert!(matches!(record.done(other), Err(Error::BadRequest(_))));
    for _ in 0..64 {
        record.note(change(Uuid::now_v7()));
    }
    assert!(record.done(change(first)).unwrap().is_none());
}
