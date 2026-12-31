use super::{WAITS, make_room, run};
use crate::{Error, Request, record::notes::Why};
use serde_json::{Value, json};
use std::{cell::Cell, time::Duration};
use uuid::Uuid;

fn listed(folders: &[Uuid]) -> Value {
    let folders: Vec<_> = folders.iter().map(|id| json!({ "id": id })).collect();
    json!({ "ok": true, "data": { "folders": folders } })
}

fn refused(code: &str) -> Value {
    json!({ "ok": false, "error": { "code": code } })
}

fn step(step: &str) -> Value {
    json!({ "ok": true, "data": { "step": step } })
}

#[test]
fn a_short_refusal_does_not_lose_the_day() {
    let folder = Uuid::now_v7();
    let mut lists = vec![Ok(listed(&[folder])), Err(Error::NotRunning)];
    let mut answers = vec![
        Ok(json!({ "ok": true })),
        Ok(refused("clock_not_set")),
        Ok(refused("busy")),
        Ok(refused("copying")),
        Ok(refused("unfinished")),
        Err(Error::Io(std::io::ErrorKind::UnexpectedEof.into())),
    ];
    let waited = Cell::new(0);
    let ask = |request: &Request| match request {
        Request::List {} => lists.pop().unwrap(),
        Request::MakeRoom {} => Ok(step("enough")),
        _ => answers.pop().unwrap(),
    };
    let failed = run(ask, |_| waited.set(waited.get() + 1)).unwrap();
    assert_eq!((failed.len(), waited.get()), (0, 6));
}

#[test]
fn a_long_refusal_ends_and_each_folder_gets_its_reason() {
    let folders = [Uuid::now_v7(), Uuid::now_v7()];
    let waited = Cell::new(0);
    let mut noted = Vec::new();
    let ask = |request: &Request| match request {
        Request::List {} => Ok(listed(&folders)),
        Request::Daily { id } if *id == folders[0] => Ok(refused("busy")),
        Request::NoteMissed { id, code } => {
            noted.push((*id, *code));
            Ok(json!({ "ok": true }))
        }
        _ => Ok(refused("clock_not_set")),
    };
    let failed = run(ask, |_| waited.set(waited.get() + 1)).unwrap();
    assert_eq!((failed.len(), waited.get()), (2, WAITS));
    assert_eq!(failed[0], json!({ "id": folders[0], "code": "busy" }));
    let expected = [(folders[0], Why::Busy), (folders[1], Why::ClockNotSet)];
    assert_eq!(noted, expected);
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
        Request::MakeRoom {} => Ok(step("kept")),
        Request::NoteMissed { code, .. } => {
            assert_eq!(*code, Why::NoSpace);
            Ok(json!({ "ok": true }))
        }
        _ => Ok(listed(&folders)),
    };
    let failed = run(ask, |_| panic!("no space does not pass by waiting")).unwrap();
    assert_eq!(failed, [json!({ "id": folders[0], "code": "no_space" })]);
    assert_eq!(done, [folders[1]]);
}

#[test]
fn a_folder_that_a_copy_uses_holds_back_no_other() {
    let folders = [Uuid::now_v7(), Uuid::now_v7()];
    let mut order = Vec::new();
    let copies = Cell::new(true);
    let ask = |request: &Request| match request {
        Request::Daily { id } if *id == folders[0] && copies.get() => Ok(refused("copying")),
        Request::Daily { id } => {
            order.push(*id);
            Ok(json!({ "ok": true }))
        }
        Request::MakeRoom {} => Ok(step("enough")),
        _ => Ok(listed(&folders)),
    };
    let failed = run(ask, |_| copies.set(false)).unwrap();
    assert_eq!((failed.len(), order), (0, vec![folders[1], folders[0]]));
}

#[test]
fn the_next_folder_waits_until_the_drive_gave_the_space_back() {
    let folders = [Uuid::now_v7(), Uuid::now_v7()];
    let mut steps = ["enough", "enough", "waiting", "removed", "enough"].to_vec();
    let mut asked = Vec::new();
    let ask = |request: &Request| match request {
        Request::MakeRoom {} => {
            let next = steps.pop().unwrap();
            asked.push(next);
            Ok(step(next))
        }
        Request::Daily { .. } => {
            asked.push("daily");
            Ok(json!({ "ok": true }))
        }
        _ => Ok(listed(&folders)),
    };
    run(ask, |_| ()).unwrap();
    let expected = [
        "enough", "daily", "removed", "waiting", "enough", "daily", "enough",
    ];
    assert_eq!(asked, expected);
}

#[test]
fn a_drive_that_never_gives_the_space_back_does_not_keep_the_run() {
    let waited = Cell::new(Duration::ZERO);
    let ask = |_: &Request| Ok(step("waiting"));
    let wait = |time| {
        waited.set(waited.get() + time);
        assert!(waited.get() <= Duration::from_mins(30));
    };
    assert_eq!(make_room(ask, wait).unwrap(), "waiting");

    let never = |_: Duration| panic!("the next run comes soon");
    assert_eq!(make_room(|_| Ok(refused("busy")), never).unwrap(), "busy");
    assert!(make_room(|_| Ok(refused("failed")), never).is_err());
}

#[test]
fn a_folder_that_was_erased_since_the_list_has_no_work_left() {
    let folders = [Uuid::now_v7(), Uuid::now_v7()];
    let mut done = Vec::new();
    let ask = |request: &Request| match request {
        Request::Daily { id } if *id == folders[0] => Ok(refused("not_found")),
        Request::Daily { id } => {
            done.push(*id);
            Ok(json!({ "ok": true }))
        }
        Request::MakeRoom {} => Ok(step("enough")),
        Request::NoteMissed { .. } => panic!("no folder missed its day"),
        _ => Ok(listed(&folders)),
    };
    let failed = run(ask, |_| panic!("an erased folder does not come back")).unwrap();
    assert_eq!((failed.len(), done), (0, vec![folders[1]]));
}

#[test]
fn a_folder_that_is_erased_before_the_network_agrees_has_no_work_left() {
    let folder = Uuid::now_v7();
    let ask = |request: &Request| match request {
        Request::List {} => Ok(listed(&[folder])),
        Request::Daily { .. } => Ok(refused("still_shared")),
        Request::MakeRoom {} => Ok(step("enough")),
        _ => panic!("no folder missed its day"),
    };
    let failed = run(ask, |_| panic!("the broker itself asks again")).unwrap();
    assert_eq!(failed, Vec::<Value>::new());
}
