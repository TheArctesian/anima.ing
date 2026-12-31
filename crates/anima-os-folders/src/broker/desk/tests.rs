mod network;

use super::{Door, Work, serve_all};
use crate::{
    Result,
    answer::answer,
    broker::agreement::Agreement,
    folders::{Folders, trial::Trial},
};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, BufRead as _, BufReader, Write as _},
    os::unix::net::UnixStream,
    sync::mpsc::{Receiver, Sender, channel},
    thread::{self, JoinHandle},
    time::Duration,
};

/// How soon the program that shares folders is asked again.
const AGAIN: Duration = Duration::from_millis(50);
/// Much longer than an answer needs, and the end of a test that would wait for ever.
const LONG: Duration = Duration::from_secs(20);

enum Coming {
    Caller(UnixStream),
    /// The socket fails.
    Failure,
    Panic,
}

impl Coming {
    fn accept(self) -> io::Result<UnixStream> {
        match self {
            Self::Caller(caller) => Ok(caller),
            Self::Failure => Err(io::Error::other("too many open files")),
            Self::Panic => panic!("a fault of the thread that takes requests in"),
        }
    }
}

/// A broker on a fake drive, whose snapshots end only when the test says so.
struct Broker {
    callers: Sender<Coming>,
    snapshot_began: Receiver<()>,
    end_snapshot: Sender<()>,
    thread: JoinHandle<bool>,
}

impl Broker {
    fn start() -> Self {
        let (asks, asked) = channel();
        let broker = Self::beside(AGAIN, move |_| {
            // Only the first question counts here.
            let _ = asks.send(());
            Ok(())
        });
        asked.recv_timeout(LONG).unwrap();
        // Its turn comes when the start is agreed.
        broker.ask(&json!({ "action": "check" }));
        broker
    }

    /// With this program that shares folders.
    fn beside(
        pause: Duration,
        follow: impl FnMut(Duration) -> Result<()> + Send + 'static,
    ) -> Self {
        let (callers, coming) = channel();
        let (began, snapshot_began) = channel();
        let (end_snapshot, ended) = channel();
        let thread = thread::spawn(move || {
            let place = tempfile::tempdir().unwrap();
            let root = place.path().join("folders");
            fs::create_dir(&root).unwrap();
            let drive = Trial::new();
            *drive.before_snapshot.borrow_mut() = Some(Box::new(move || {
                began.send(()).unwrap();
                ended.recv_timeout(LONG).unwrap();
            }));
            let record = root.with_file_name("folders.json");
            let folders = Folders::open(&root, &record, drive).unwrap();
            let door = Door {
                open: Trial::new,
                owner: rustix::process::geteuid().as_raw(),
            };
            let callers = coming.into_iter().map(Coming::accept);
            let mut agreement = Agreement::new(follow, &folders.facts());
            agreement.pause = pause;
            let act = |folders: &mut Folders<_>, request, _: &UnixStream| {
                answer(folders, request, Some(1_800_000_000))
            };
            let work = Work {
                folders,
                act,
                agreement,
            };
            serve_all(callers, door, work).is_ok()
        });
        Self {
            callers,
            snapshot_began,
            end_snapshot,
            thread,
        }
    }

    fn send(&self, request: &Value) -> UnixStream {
        let (mut near, far) = UnixStream::pair().unwrap();
        near.set_read_timeout(Some(LONG / 2)).unwrap();
        near.write_all(format!("{request}\n").as_bytes()).unwrap();
        self.callers.send(Coming::Caller(far)).unwrap();
        near
    }

    fn ask(&self, request: &Value) -> Value {
        reply(self.send(request))
    }

    fn list(&self) -> Value {
        self.ask(&json!({ "action": "list" }))["data"].take()
    }

    fn folder(&self) -> Value {
        let create = json!({ "action": "create", "name": "Films", "limitBytes": 1_u64 << 30 });
        self.ask(&create)["data"]["id"].take()
    }

    fn stop(self) {
        drop(self.callers);
        assert!(self.thread.join().unwrap());
    }
}

fn reply(caller: UnixStream) -> Value {
    let mut line = String::new();
    let read = BufReader::new(caller).read_line(&mut line);
    read.expect("the broker did not answer in time");
    serde_json::from_str(&line).unwrap()
}

#[test]
fn a_list_does_not_wait_for_a_restore_point() {
    let broker = Broker::start();
    let folder = broker.folder();
    assert_eq!(broker.list()["changeSeconds"], Value::Null);
    let point = broker.send(&json!({ "action": "add-point", "id": folder }));
    broker.snapshot_began.recv_timeout(LONG).unwrap();

    // The point is in the record of the server now, and not on the drive.
    let during = broker.list();
    assert_eq!(during["folders"][0]["points"], 0);
    assert!(during["changeSeconds"].is_u64());

    broker.end_snapshot.send(()).unwrap();
    assert_eq!(reply(point)["ok"], true);
    let after = broker.list();
    assert_eq!(after["folders"][0]["points"], 1);
    assert_eq!(after["changeSeconds"], Value::Null);
    broker.stop();
}

#[test]
fn changes_keep_their_order_and_one_whose_caller_left_is_not_made() {
    let broker = Broker::start();
    let folder = broker.folder();
    let point = broker.send(&json!({ "action": "add-point", "id": folder }));
    broker.snapshot_began.recv_timeout(LONG).unwrap();
    let rename = |name| broker.send(&json!({ "action": "rename", "id": folder, "name": name }));
    let first = rename("Old films");
    drop(rename("Nobody waits"));
    let shown = broker.send(&json!({ "action": "show", "id": folder }));
    assert_eq!(broker.list()["folders"][0]["name"], "Films");

    broker.end_snapshot.send(()).unwrap();
    assert!(
        [point, first]
            .map(reply)
            .iter()
            .all(|told| told["ok"] == true)
    );
    assert_eq!(reply(shown)["data"]["name"], "Old films");
    let after = broker.list();
    assert_eq!(after["folders"][0]["name"], "Old films");
    assert_eq!(after["changeSeconds"], Value::Null);
    broker.stop();
}

#[test]
fn a_change_that_fails_waits_in_no_list() {
    let broker = Broker::start();
    let unknown = uuid::Uuid::now_v7();
    let refused = broker.ask(&json!({ "action": "add-point", "id": unknown }));
    assert_eq!(refused["error"]["code"], "not_found");
    assert_eq!(broker.list()["changeSeconds"], Value::Null);
    broker.stop();
}

#[test]
fn a_caller_that_finds_no_place_is_told_that_the_server_is_busy() {
    let broker = Broker::start();
    let folder = broker.folder();
    let point = broker.send(&json!({ "action": "add-point", "id": folder }));
    broker.snapshot_began.recv_timeout(LONG).unwrap();
    let show = json!({ "action": "show", "id": folder });
    let waiting: Vec<_> = (0..super::TURNS).map(|_| broker.send(&show)).collect();
    assert_eq!(broker.ask(&show)["error"]["code"], "busy");
    assert_eq!(broker.list()["folders"][0]["id"], folder);

    broker.end_snapshot.send(()).unwrap();
    assert_eq!(reply(point)["ok"], true);
    assert!(
        waiting
            .into_iter()
            .all(|caller| reply(caller)["ok"] == true)
    );
    broker.stop();
}

#[test]
fn a_broker_that_can_take_no_caller_ends_after_the_change_that_runs() {
    for end in [Coming::Failure, Coming::Panic] {
        let broker = Broker::start();
        let folder = broker.folder();
        let point = broker.send(&json!({ "action": "add-point", "id": folder }));
        broker.snapshot_began.recv_timeout(LONG).unwrap();
        let next = broker.send(&json!({ "action": "add-point", "id": folder }));
        // The list tells that the thread took the request before it.
        broker.list();
        broker.callers.send(end).unwrap();
        // It drops the other end when it is gone.
        while broker.callers.send(Coming::Failure).is_ok() {
            thread::sleep(Duration::from_millis(5));
        }

        broker.end_snapshot.send(()).unwrap();
        assert_eq!(reply(point)["ok"], true);
        assert_eq!(reply(next)["error"]["code"], "busy");
        assert!(!broker.thread.join().unwrap(), "systemd starts it again");
    }
}
