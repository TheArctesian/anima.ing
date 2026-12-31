//! What a list shows while the program that shares folders does not agree.
use super::{AGAIN, Broker, LONG, reply};
use crate::Error;
use serde_json::{Value, json};
use std::{
    sync::mpsc::{Receiver, Sender, channel},
    time::Duration,
};

/// Who shares folders: each question waits for one answer of the test.
fn sharing(pause: Duration, at_start: bool) -> (Broker, Receiver<()>, Sender<bool>) {
    let (asks, asked) = channel();
    let (agrees, answers) = channel::<bool>();
    agrees.send(at_start).unwrap();
    let broker = Broker::beside(pause, move || {
        asks.send(()).unwrap();
        let agrees = answers.recv_timeout(LONG).unwrap();
        agrees.then_some(()).ok_or(Error::StillShared)
    });
    asked.recv_timeout(LONG).unwrap();
    (broker, asked, agrees)
}

fn shown(list: &Value) -> Vec<(&str, bool)> {
    let folders = list["folders"].as_array().unwrap().iter();
    let shown = folders.map(|folder| {
        (
            folder["name"].as_str().unwrap(),
            !folder["removed"].is_null(),
        )
    });
    shown.collect()
}

#[test]
fn a_list_shows_a_change_of_a_share_only_when_the_network_agrees() {
    let (broker, asked, agrees) = sharing(AGAIN, true);
    agrees.send(true).unwrap();
    let id = broker.folder();
    asked.recv_timeout(LONG).unwrap();
    let mut before = ("Films", false);
    for (request, after) in [
        (
            json!({ "action": "rename", "id": id, "name": "Old" }),
            ("Old", false),
        ),
        (
            json!({ "action": "remove", "id": id, "confirm": "Old" }),
            ("Old", true),
        ),
        (json!({ "action": "undelete", "id": id }), ("Old", false)),
    ] {
        let not_yet = |step| {
            let list = broker.list();
            assert_eq!(shown(&list), [before], "{request} {step}");
            assert!(list["changeSeconds"].is_u64(), "{request} {step}");
        };
        let caller = broker.send(&request);
        asked.recv_timeout(LONG).unwrap();
        not_yet("while it ends the connections");

        agrees.send(false).unwrap();
        assert_eq!(reply(caller)["error"]["code"], "still_shared");
        not_yet("after it refused");

        // Nobody asks for anything, and it is asked again.
        asked.recv_timeout(LONG).unwrap();
        agrees.send(false).unwrap();
        asked.recv_timeout(LONG).unwrap();
        not_yet("while it is asked again");
        agrees.send(true).unwrap();
        // The next change has its turn after that.
        broker.ask(&json!({ "action": "show", "id": id }));
        let list = broker.list();
        assert_eq!(
            (shown(&list), &list["changeSeconds"]),
            (vec![after], &Value::Null)
        );
        before = after;
    }
    broker.stop();
}

#[test]
fn another_change_is_made_while_the_network_does_not_agree_and_is_shown_later() {
    let (broker, asked, agrees) = sharing(Duration::from_secs(1), true);
    agrees.send(true).unwrap();
    let id = broker.folder();
    asked.recv_timeout(LONG).unwrap();
    agrees.send(false).unwrap();
    let renamed = broker.ask(&json!({ "action": "rename", "id": id, "name": "Old" }));
    assert_eq!(renamed["error"]["code"], "still_shared");
    asked.recv_timeout(LONG).unwrap();

    // Two requests come before the next answer: one of another thing, and the way back.
    let limit = 2_u64 << 30;
    let larger = broker.send(&json!({ "action": "set-limit", "id": id, "limitBytes": limit }));
    let back = broker.send(&json!({ "action": "rename", "id": id, "name": "Films" }));
    assert_eq!(broker.list()["folders"][0]["limitBytes"], 1_u64 << 30);
    for answer in [false, false, true] {
        agrees.send(answer).unwrap();
    }
    assert_eq!(reply(larger)["ok"], true);
    // Nobody knew what was shared after the refusal, so the first name is told too.
    assert_eq!(reply(back)["error"]["code"], "still_shared");
    for _ in 0..3 {
        asked.recv_timeout(LONG).unwrap();
    }
    broker.ask(&json!({ "action": "show", "id": id }));
    let list = broker.list();
    assert_eq!(shown(&list), [("Films", false)]);
    assert_eq!(list["folders"][0]["limitBytes"], limit);
    assert_eq!(list["changeSeconds"], Value::Null);
    broker.stop();
}

#[test]
fn a_start_that_the_network_does_not_agree_with_is_told_in_the_list() {
    let (broker, asked, agrees) = sharing(AGAIN, false);
    asked.recv_timeout(LONG).unwrap();
    let list = broker.send(&json!({ "action": "list" }));
    assert!(reply(list)["data"]["changeSeconds"].is_u64());
    agrees.send(true).unwrap();
    broker.ask(&json!({ "action": "check" }));
    assert_eq!(broker.list()["changeSeconds"], Value::Null);
    broker.stop();
}
