use super::super::tell;
use super::follow;
use crate::Error;
use serde_json::json;
use std::{
    io::{Read as _, Write as _},
    os::unix::net::UnixListener,
    path::PathBuf,
    thread::JoinHandle,
};

/// A program that takes one request and gives this answer.
fn sharing(answer: &'static str) -> (tempfile::TempDir, PathBuf, JoinHandle<String>) {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("broker.sock");
    let listener = UnixListener::bind(&path).unwrap();
    let heard = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut asked = String::new();
        stream.read_to_string(&mut asked).unwrap();
        stream.write_all(answer.as_bytes()).unwrap();
        asked
    });
    (place, path, heard)
}

#[test]
fn the_answer_waits_until_the_shares_agree() {
    let (_place, path, heard) =
        sharing("{\"version\":1,\"ok\":true,\"data\":{\"state\":\"on\"}}\n");
    assert_eq!(tell(&path, Ok(json!({})), true).unwrap(), json!({}));
    assert_eq!(heard.join().unwrap(), r#"{"action":"follow"}"#);
}

#[test]
fn access_that_did_not_end_is_never_a_good_answer() {
    for answer in [
        "{\"ok\":false,\"error\":{\"code\":\"still_open\"}}\n",
        "",
        "{",
    ] {
        let (_place, path, _heard) = sharing(answer);
        let told = tell(&path, Ok(json!({})), true);
        assert!(matches!(told, Err(Error::StillShared)), "{answer}");
    }
}

/// It stopped before it read the request, so the shares can still be the earlier ones.
#[test]
fn a_program_that_stops_early_is_not_a_good_answer() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("broker.sock");
    let listener = UnixListener::bind(&path).unwrap();
    let stops = std::thread::spawn(move || drop(listener.accept().unwrap()));
    let told = tell(&path, Ok(json!({})), true);
    assert!(matches!(told, Err(Error::StillShared)));
    stops.join().unwrap();
}

#[test]
fn a_change_that_failed_is_told_too_and_keeps_its_own_error() {
    let (_place, path, heard) = sharing("{\"ok\":true}\n");
    assert!(matches!(
        tell(&path, Err(Error::Missing), true),
        Err(Error::Missing)
    ));
    assert_ne!(heard.join().unwrap(), "");
}

#[test]
fn without_the_program_nothing_is_shared_and_nothing_waits() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("broker.sock");
    follow(&path).unwrap();
    drop(UnixListener::bind(&path).unwrap());
    follow(&path).unwrap();
    // Without a change of a folder nobody is asked.
    assert!(tell(&place.path().join("none"), Ok(json!({})), false).is_ok());
}
