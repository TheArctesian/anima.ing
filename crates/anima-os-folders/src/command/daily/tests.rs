use super::{WAITS, run};
use crate::{Error, Request};
use serde_json::{Value, json};
use std::cell::Cell;
use uuid::Uuid;

fn listed(folders: &[Uuid]) -> Value {
    let folders: Vec<_> = folders.iter().map(|id| json!({ "id": id })).collect();
    json!({ "ok": true, "data": { "folders": folders } })
}

fn refused(code: &str) -> Value {
    json!({ "ok": false, "error": { "code": code } })
}

#[test]
fn a_short_refusal_does_not_lose_the_day() {
    let folder = Uuid::now_v7();
    let mut answers = vec![
        Ok(json!({ "ok": true })),
        Ok(refused("clock_not_set")),
        Ok(refused("busy")),
        Ok(refused("unfinished")),
        Ok(listed(&[folder])),
        Err(Error::Io(std::io::ErrorKind::UnexpectedEof.into())),
        Err(Error::NotRunning),
    ];
    let waited = Cell::new(0);
    let ask = |_: &Request| answers.pop().unwrap();
    let failed = run(ask, || waited.set(waited.get() + 1)).unwrap();
    assert_eq!((failed.len(), waited.get()), (0, 5));
}

#[test]
fn a_long_refusal_ends_and_names_each_folder() {
    let folders = [Uuid::now_v7(), Uuid::now_v7()];
    let waited = Cell::new(0);
    let ask = |request: &Request| match request {
        Request::List {} => Ok(listed(&folders)),
        _ => Ok(refused("busy")),
    };
    let failed = run(ask, || waited.set(waited.get() + 1)).unwrap();
    assert_eq!((failed.len(), waited.get()), (2, WAITS));
    assert_eq!(failed[0], json!({ "id": folders[0], "code": "busy" }));
}

#[test]
fn one_failed_folder_does_not_stop_the_others() {
    let folders = [Uuid::now_v7(), Uuid::now_v7()];
    let mut done = Vec::new();
    let ask = |request: &Request| match request {
        Request::Daily { id } if *id == folders[0] => Ok(refused("no_space")),
        Request::Daily { id } => {
            done.push(*id);
            Ok(json!({ "ok": true }))
        }
        _ => Ok(listed(&folders)),
    };
    let failed = run(ask, || panic!("no space does not pass by waiting")).unwrap();
    assert_eq!(failed, [json!({ "id": folders[0], "code": "no_space" })]);
    assert_eq!(done, [folders[1]]);
}
