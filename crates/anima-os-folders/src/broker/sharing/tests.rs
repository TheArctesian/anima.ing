use super::super::agreement::Agreement;
use super::Shares;
use crate::{Error, Result, known::Known};
use serde_json::{Value, json};
use std::{
    io::{Read as _, Write as _},
    os::unix::net::UnixListener,
    path::PathBuf,
    thread::JoinHandle,
    time::Duration,
};

fn shares(socket: PathBuf, are_closed: fn() -> bool) -> Shares {
    Shares {
        socket,
        are_closed,
        patience: Duration::from_millis(300),
    }
}

/// What the caller of a change hears. The change is one that the network must know, or not.
fn tell(shares: &Shares, answered: Result<Value>, changed: bool) -> Result<Value> {
    let folder = Known {
        id: uuid::Uuid::now_v7(),
        name: "Films".into(),
        files: PathBuf::new(),
        removed: true,
    };
    let known = changed.then_some(folder).into_iter().collect();
    Agreement::new(|| shares.follow()).after(known, answered)
}

/// A program that takes one request and gives this answer.
fn sharing(answer: &'static str) -> (tempfile::TempDir, Shares, JoinHandle<String>) {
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
    // Samba runs, so only the program can say that all is well.
    (place, shares(path, || false), heard)
}

#[test]
fn the_answer_waits_until_the_shares_agree() {
    let (_place, shares, heard) =
        sharing("{\"version\":1,\"ok\":true,\"data\":{\"state\":\"on\"}}\n");
    assert_eq!(tell(&shares, Ok(json!({})), true).unwrap(), json!({}));
    assert_eq!(heard.join().unwrap(), r#"{"action":"follow"}"#);
}

#[test]
fn access_that_did_not_end_is_never_a_good_answer() {
    for answer in [
        "{\"ok\":false,\"error\":{\"code\":\"still_open\"}}\n",
        "",
        "{",
    ] {
        let (_place, shares, _heard) = sharing(answer);
        let told = tell(&shares, Ok(json!({})), true);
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
    let told = tell(&shares(path, || false), Ok(json!({})), true);
    assert!(matches!(told, Err(Error::StillShared)));
    stops.join().unwrap();
}

#[test]
fn a_change_that_failed_is_told_too_and_keeps_its_own_error() {
    let (_place, shares, heard) = sharing("{\"ok\":true}\n");
    assert!(matches!(
        tell(&shares, Err(Error::Missing), true),
        Err(Error::Missing)
    ));
    assert_ne!(heard.join().unwrap(), "");
}

#[test]
fn without_the_program_only_a_stopped_samba_is_a_good_answer() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("broker.sock");
    for step in ["no socket", "a socket of a program that ended"] {
        shares(path.clone(), || true).follow().unwrap();
        let told = tell(&shares(path.clone(), || false), Ok(json!({})), true);
        assert!(matches!(told, Err(Error::StillShared)), "{step}");
        drop(UnixListener::bind(&path));
    }
    // Without a change of a folder nobody is asked.
    assert!(tell(&shares(path, || false), Ok(json!({})), false).is_ok());
}

/// The program starts again after a fault, with Samba still in its stop.
#[test]
fn a_program_that_comes_back_is_asked() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("broker.sock");
    let late = path.clone();
    let program = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        let listener = UnixListener::bind(late).unwrap();
        let (mut stream, _) = listener.accept().unwrap();
        stream.read_to_end(&mut Vec::new()).unwrap();
        stream.write_all(b"{\"ok\":true}\n").unwrap();
    });
    let patient = Shares {
        patience: Duration::from_secs(20),
        ..shares(path, || false)
    };
    patient.follow().unwrap();
    program.join().unwrap();
}
