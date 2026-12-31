//! What a list shows while the program that shares folders does not agree.
use super::{AGAIN, Broker, LONG, reply};
use crate::Error;
use serde_json::{Value, json};
use std::{
    sync::mpsc::{Receiver, Sender, channel},
    time::Duration,
};

/// Who shares folders: each question tells how long it may take, and waits for one answer of the test.
fn sharing(pause: Duration, at_start: bool) -> (Broker, Receiver<Duration>, Sender<bool>) {
    let (asks, asked) = channel();
    let (agrees, answers) = channel::<bool>();
    agrees.send(at_start).unwrap();
    let broker = Broker::beside(pause, move |limit| {
        asks.send(limit).unwrap();
        let agrees = answers.recv_timeout(LONG).unwrap();
        agrees.then_some(()).ok_or(Error::StillShared)
    });
    asked.recv_timeout(LONG).unwrap();
    (broker, asked, agrees)
}

/// A server with the folder Films, and nothing that is asked again in time.
fn agreed() -> (Broker, Receiver<Duration>, Sender<bool>, Value) {
    let (broker, asked, agrees) = sharing(LONG, true);
    agrees.send(true).unwrap();
    let id = broker.folder();
    asked.recv_timeout(LONG).unwrap();
    (broker, asked, agrees, id)
}

fn code(reply: &Value) -> &str {
    reply["error"]["code"].as_str().unwrap_or("none")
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
fn another_change_is_made_and_shown_while_the_network_does_not_agree() {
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
    for answer in [false, false, true] {
        agrees.send(answer).unwrap();
    }
    assert_eq!(reply(larger)["ok"], true);
    assert_eq!(broker.list()["folders"][0]["limitBytes"], limit);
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
fn the_same_rename_again_is_no_good_answer_while_the_network_does_not_agree() {
    let (broker, asked, agrees, id) = agreed();
    let rename = json!({ "action": "rename", "id": id, "name": "Old" });
    for _ in 0..2 {
        agrees.send(false).unwrap();
        assert_eq!(code(&broker.ask(&rename)), "still_shared");
        asked.try_recv().unwrap();
    }
    agrees.send(true).unwrap();
    assert_eq!(broker.ask(&rename)["ok"], true);
    asked.try_recv().unwrap();
    // It agrees now, so the same words need no question.
    assert_eq!(broker.ask(&rename)["ok"], true);
    asked.try_recv().unwrap_err();
    broker.stop();
}

#[test]
fn who_makes_a_folder_gets_its_identifier_also_when_the_network_does_not_agree() {
    let (broker, asked, agrees) = sharing(AGAIN, true);
    agrees.send(false).unwrap();
    let id = broker.folder();
    assert!(id.is_string(), "{id}");
    let list = broker.list();
    assert_eq!(shown(&list), [("Films", false)]);
    assert!(list["changeSeconds"].is_u64());

    asked.recv_timeout(LONG).unwrap();
    asked.recv_timeout(LONG).unwrap();
    agrees.send(true).unwrap();
    broker.ask(&json!({ "action": "check" }));
    assert_eq!(broker.list()["changeSeconds"], Value::Null);
    broker.stop();
}

#[test]
fn a_refusal_holds_back_only_the_names_and_what_is_gone() {
    let (broker, _asked, agrees, films) = agreed();
    agrees.send(true).unwrap();
    let create = |name| json!({ "action": "create", "name": name, "limitBytes": 1_u64 << 30 });
    let photos = broker.ask(&create("Photos"))["data"]["id"].take();
    let refused = |request: Value| {
        agrees.send(false).unwrap();
        assert_eq!(code(&broker.ask(&request)), "still_shared", "{request}");
    };
    refused(json!({ "action": "rename", "id": films, "name": "Old" }));

    let point = broker.send(&json!({ "action": "add-point", "id": films }));
    broker.snapshot_began.recv_timeout(LONG).unwrap();
    broker.end_snapshot.send(()).unwrap();
    assert_eq!(reply(point)["ok"], true);
    agrees.send(false).unwrap();
    let music = broker.ask(&create("Music"))["data"]["id"].take();
    let list = broker.list();
    assert_eq!(list["folders"][0]["points"], 1);
    let first = [("Films", false), ("Photos", false), ("Music", false)];
    assert_eq!(shown(&list), first);

    // A person could share the new folder too, since a list showed it.
    refused(json!({ "action": "rename", "id": music, "name": "Songs" }));
    refused(json!({ "action": "remove", "id": photos, "confirm": "Photos" }));
    refused(json!({ "action": "purge", "id": photos, "confirm": "Photos" }));
    let gone = json!({ "action": "show", "id": photos });
    assert_eq!(code(&broker.ask(&gone)), "not_found");
    let list = broker.list();
    assert_eq!(shown(&list), first);
    assert!(list["changeSeconds"].is_u64());

    agrees.send(true).unwrap();
    broker.ask(&json!({ "action": "rename", "id": films, "name": "Older" }));
    let list = broker.list();
    assert_eq!(shown(&list), [("Older", false), ("Songs", false)]);
    assert_eq!(list["changeSeconds"], Value::Null);
    broker.stop();
}

#[test]
fn a_question_that_nobody_asked_for_holds_up_the_next_change_only_for_a_short_time() {
    let (broker, asked, agrees) = sharing(AGAIN, false);
    let (person, alone) = (Duration::from_mins(1), Duration::from_secs(10));
    assert_eq!(asked.recv_timeout(LONG).unwrap(), alone);
    let made =
        broker.send(&json!({ "action": "create", "name": "Films", "limitBytes": 1_u64 << 30 }));
    // The change waits behind this question, and has its own one next.
    broker.list();
    agrees.send(false).unwrap();
    assert_eq!(asked.recv_timeout(LONG).unwrap(), person);
    agrees.send(true).unwrap();
    assert_eq!(reply(made)["ok"], true);
    broker.stop();
}

/// The first question of a start still waits for its answer.
#[test]
fn the_first_list_of_a_start_does_not_wait_for_the_network() {
    let (asks, asked) = channel();
    let (agrees, answer) = channel();
    let broker = Broker::beside(AGAIN, move |_| {
        asks.send(()).unwrap();
        answer.recv_timeout(LONG).unwrap()
    });
    asked.recv_timeout(LONG).unwrap();
    assert!(broker.list()["changeSeconds"].is_u64());
    agrees.send(Ok(())).unwrap();
    broker.ask(&json!({ "action": "check" }));
    assert_eq!(broker.list()["changeSeconds"], Value::Null);
    broker.stop();
}
