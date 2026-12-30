use super::{MAX_REQUEST, serve_one, tell_ready};
use crate::Request;
use serde_json::{Value, json};
use std::{
    io::{Read as _, Write as _},
    net::Shutdown,
    os::unix::net::{UnixDatagram, UnixStream},
};

fn exchange(sent: &[u8], owner: u32) -> (bool, String) {
    let (mut near, far) = UnixStream::pair().unwrap();
    near.write_all(sent).unwrap();
    near.shutdown(Shutdown::Write).unwrap();
    let mut asked = false;
    let served = serve_one(&far, owner, |request| {
        asked = true;
        assert_eq!(request, Request::List {});
        Ok(json!({ "folders": [] }))
    });
    drop(far);
    // A refused caller can see a reset after the reply, because the broker left its text unread.
    let mut reply = Vec::new();
    let _ = near.read_to_end(&mut reply);
    let reply = String::from_utf8(reply).unwrap();
    assert_eq!(served.is_ok(), !reply.is_empty());
    (asked, reply)
}

fn own() -> u32 {
    rustix::process::geteuid().as_raw()
}

#[test]
fn a_request_gets_one_result() {
    let (asked, reply) = exchange(b"{\"action\":\"list\"}\n", own());
    assert!(asked);
    let reply: Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(reply, json!({"version":1,"ok":true,"data":{"folders":[]}}));
}

#[test]
fn another_account_gets_no_answer() {
    let (asked, reply) = exchange(b"{\"action\":\"list\"}\n", own() + 1);
    assert!(!asked && reply.is_empty());
}

#[test]
fn a_bad_request_is_refused_before_any_work() {
    let limit = usize::try_from(MAX_REQUEST).unwrap();
    let mut long = b"{\"action\":\"list\"}".to_vec();
    long.resize(limit, b' ');
    long.push(b'\n');
    let extra = b"{\"action\":\"list\",\"path\":\"/etc\"}\n".to_vec();
    let cut = b"{\"action\":\"list\"}".to_vec();
    for sent in [long, extra, cut] {
        let (asked, reply) = exchange(&sent, own());
        assert!(!asked);
        let reply: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(reply["error"]["code"], "bad_request");
    }
}

#[test]
fn systemd_hears_that_the_socket_is_open() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("notify");
    let systemd = UnixDatagram::bind(&path).unwrap();
    systemd.set_nonblocking(true).unwrap();
    tell_ready(Some(path.as_os_str())).unwrap();
    let mut heard = [0; 16];
    let length = systemd.recv(&mut heard).unwrap();
    assert_eq!(&heard[..length], b"READY=1");
    tell_ready(None).unwrap();
}

#[test]
fn a_request_whose_caller_gave_up_is_not_carried_out() {
    for sent in [&b"{\"action\":\"list\"}\n"[..], b"{}\n"] {
        let (mut near, far) = UnixStream::pair().unwrap();
        near.write_all(sent).unwrap();
        drop(near);
        let mut asked = false;
        let served = serve_one(&far, own(), |_| {
            asked = true;
            Ok(json!({}))
        });
        assert!(!asked && served.is_ok());
    }
}

#[test]
fn a_broker_that_does_not_run_is_told_apart() {
    assert!(!std::path::Path::new(super::SOCKET).exists());
    assert_eq!(
        super::ask(&Request::List {}).unwrap_err().code(),
        "not_running"
    );
}

#[test]
fn a_broker_that_stops_during_its_work_is_not_a_wrong_request() {
    let (near, far) = UnixStream::pair().unwrap();
    far.shutdown(std::net::Shutdown::Write).unwrap();
    let answer = super::exchange(&near, &Request::List {});
    assert_eq!(answer.unwrap_err().code(), "failed");
}
