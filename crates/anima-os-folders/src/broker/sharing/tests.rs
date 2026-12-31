use super::super::agreement::Agreement;
use super::Shares;
use crate::{
    Error, Result,
    folders::{
        Folders,
        trial::{GIB, Trial},
    },
};
use serde_json::{Value, json};
use std::{
    io::{Read as _, Write as _},
    os::unix::net::UnixListener,
    path::PathBuf,
    thread::JoinHandle,
    time::Duration,
};

fn shares(socket: PathBuf, are_closed: fn(Duration) -> bool) -> Shares {
    Shares {
        socket,
        are_closed,
        patience: Duration::from_millis(300),
    }
}

const LONG: Duration = Duration::from_secs(20);

/// What the caller of a change hears. The change is one that the network must know, or not.
fn tell(shares: &Shares, answered: Result<Value>, changed: bool) -> Result<Value> {
    let place = tempfile::tempdir().unwrap();
    let record = place.path().join("folders.json");
    let mut folders = Folders::open(place.path(), &record, Trial::new()).unwrap();
    folders.create("Films".into(), GIB, None).unwrap();
    let mut agreement = Agreement::new(|limit| shares.follow(limit), &folders.facts());
    let known = if changed { Vec::new() } else { folders.known() };
    agreement.after(known, false, answered)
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
    (place, shares(path, |_| false), heard)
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
    let told = tell(&shares(path, |_| false), Ok(json!({})), true);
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
        shares(path.clone(), |_| true).follow(LONG).unwrap();
        let told = tell(&shares(path.clone(), |_| false), Ok(json!({})), true);
        assert!(matches!(told, Err(Error::StillShared)), "{step}");
        drop(UnixListener::bind(&path));
    }
    // Without a change of a folder nobody is asked.
    assert!(tell(&shares(path, |_| false), Ok(json!({})), false).is_ok());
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
        ..shares(path, |_| false)
    };
    patient.follow(LONG).unwrap();
    program.join().unwrap();
}

/// A program that hangs: it takes no connection, and the queue at its socket is full.
#[test]
fn a_program_that_hangs_keeps_the_broker_no_longer_than_the_limit() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("broker.sock");
    let listener = UnixListener::bind(&path).unwrap();
    rustix::net::listen(&listener, 0).unwrap();
    let (ends, ended) = std::sync::mpsc::channel();
    let patient = Shares {
        patience: LONG,
        ..shares(path, |_| false)
    };
    std::thread::spawn(move || {
        // The first ones fill the queue and get no answer, and the last one finds no place.
        for _ in 0..3 {
            let told = patient.follow(Duration::from_millis(200));
            ends.send(matches!(told, Err(Error::StillShared))).unwrap();
        }
    });
    for _ in 0..3 {
        assert!(ended.recv_timeout(LONG / 2).unwrap());
    }
}
