use std::{
    io::{Read as _, Write as _},
    net::Shutdown,
    os::{fd::AsFd as _, unix::net::UnixStream},
};

use serde_json::{Value, json};

use super::{MAX_REQUEST, events, exchange, request, serve_one};

const SECRET: &str =
    r#"{"action":"add-person","name":"Anna","password":"correct horse","folders":[]}"#;

fn own() -> u32 {
    rustix::process::geteuid().as_raw()
}

fn served(sent: &[u8], owner: u32) -> (bool, String) {
    let (mut near, far) = UnixStream::pair().unwrap();
    near.write_all(sent).unwrap();
    near.shutdown(Shutdown::Write).unwrap();
    let mut asked = false;
    let _ = serve_one(&far, owner, |_| {
        asked = true;
        Ok(json!({}))
    });
    drop(far);
    // A refused caller can see a reset, because the broker left its text unread.
    let mut reply = Vec::new();
    let _ = near.read_to_end(&mut reply);
    (asked, String::from_utf8(reply).unwrap())
}

#[test]
fn only_root_gets_an_answer() {
    let (asked, reply) = served(SECRET.as_bytes(), own());
    let reply: Value = serde_json::from_str(&reply).unwrap();
    assert!(asked && reply == json!({"version": 1, "ok": true, "data": {}}));
    let (asked, reply) = served(SECRET.as_bytes(), own() + 1);
    assert!(!asked && reply.is_empty());
}

#[test]
fn a_bad_request_is_refused_with_no_word_of_it() {
    let long = SECRET.repeat(usize::try_from(MAX_REQUEST).unwrap() / SECRET.len() + 1);
    let cut = &SECRET[..SECRET.len() - 1];
    let two = format!("{SECRET}\n{SECRET}");
    for sent in [cut, &two] {
        let (asked, reply) = served(sent.as_bytes(), own());
        assert!(!asked && !reply.contains("horse"), "{reply}");
        assert!(reply.contains("bad_request"), "{reply}");
    }
    let refused = request(long.as_bytes());
    assert_eq!(refused["error"]["code"], "bad_request");
}

#[test]
fn a_caller_that_gave_up_changes_nothing() {
    let (mut near, far) = UnixStream::pair().unwrap();
    near.write_all(SECRET.as_bytes()).unwrap();
    drop(near);
    let done = serve_one(&far, own(), |_| panic!("the caller is gone"));
    assert!(done.is_ok());
}

#[test]
fn a_broker_that_does_not_run_and_one_that_stopped_are_told_apart() {
    assert_eq!(request(SECRET.as_bytes())["error"]["code"], "not_running");
    let (near, far) = UnixStream::pair().unwrap();
    far.shutdown(Shutdown::Write).unwrap();
    let stopped = exchange(&near, SECRET.as_bytes()).unwrap_err();
    assert_eq!(stopped.code(), "failed");
}

/// The kernel lets every program hear of changes, and an empty socket never waits.
#[test]
fn the_events_of_the_kernel_can_be_heard() {
    let events = events::open().unwrap();
    events::drain(events.as_fd());
}
