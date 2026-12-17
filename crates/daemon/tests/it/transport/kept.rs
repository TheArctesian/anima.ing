//! The daemon keeps a connection to the socket of the link open while the hub keeps it alive, and
//! never sends a written request twice.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anima_daemon::hub::answer::{Answer, Cause};
use anima_daemon::hub::{HubClient, TIMEOUT};
use daemon_core::wire::{DaemonToken, PushAccepted};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::Barrier;

use super::{batch, private_folder, token};

/// What the stand-in for the link does with each request, in the order the requests come.
#[derive(Clone)]
enum Then {
    Answer,
    /// Answers, then closes the connection as a hub does at its idle limit.
    AnswerAndClose,
    /// Closes the connection with no answer, after the whole request came.
    HangUp,
    /// Answers when three requests wait for an answer together.
    AnswerThird(Arc<Barrier>),
}

#[derive(Default)]
struct Seen {
    connections: usize,
    requests: usize,
}

struct Link {
    seen: Arc<Mutex<Seen>>,
}

impl Link {
    fn at(socket: &Path, keep_alive: Option<&'static str>, script: Vec<Then>) -> Self {
        let listener = UnixListener::bind(socket).expect("a socket");
        let seen = Arc::new(Mutex::new(Seen::default()));
        let script = Arc::new(Mutex::new(VecDeque::from(script)));
        let counted = seen.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                counted.lock().expect("lock").connections += 1;
                tokio::spawn(serve(stream, keep_alive, script.clone(), counted.clone()));
            }
        });
        Self { seen }
    }

    fn connections(&self) -> usize {
        self.seen.lock().expect("lock").connections
    }

    fn requests(&self) -> usize {
        self.seen.lock().expect("lock").requests
    }
}

async fn serve(
    mut stream: UnixStream,
    keep_alive: Option<&'static str>,
    script: Arc<Mutex<VecDeque<Then>>>,
    seen: Arc<Mutex<Seen>>,
) {
    let answer = match keep_alive {
        Some(limit) => format!("HTTP/1.1 204 No Content\r\nKeep-Alive: {limit}\r\n\r\n"),
        None => "HTTP/1.1 204 No Content\r\n\r\n".to_owned(),
    };
    while read_request(&mut stream).await {
        seen.lock().expect("lock").requests += 1;
        let then = script
            .lock()
            .expect("lock")
            .pop_front()
            .unwrap_or(Then::Answer);
        if let Then::AnswerThird(all) = &then {
            all.wait().await;
        }
        if matches!(then, Then::HangUp) {
            return;
        }
        stream.write_all(answer.as_bytes()).await.expect("answer");
        if matches!(then, Then::AnswerAndClose) {
            return;
        }
    }
}

/// Reads one request, head and body; false at the end of the connection.
async fn read_request(stream: &mut UnixStream) -> bool {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0_u8];
        if stream.read_exact(&mut byte).await.is_err() {
            return false;
        }
        head.push(byte[0]);
    }
    let head = String::from_utf8(head)
        .expect("a text head")
        .to_ascii_lowercase();
    let length = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .map_or(0, |value| value.trim().parse().expect("a length"));
    let mut body = vec![0_u8; length];
    stream.read_exact(&mut body).await.is_ok()
}

async fn push(client: &HubClient) -> Answer<Option<PushAccepted>> {
    client.push(&token(), &batch()).await
}

async fn push_as(client: &HubClient, device: u8) -> Answer<Option<PushAccepted>> {
    client
        .push(&DaemonToken::from_random([device; 32]), &batch())
        .await
}

fn client(socket: &Path) -> HubClient {
    HubClient::over_link(socket, TIMEOUT).expect("a client")
}

#[tokio::test]
async fn k8_1_a_second_push_goes_on_the_connection_that_the_hub_keeps_alive() {
    let folder = private_folder();
    let socket = folder.path().join("link.sock");
    let link = Link::at(&socket, Some("timeout=10"), vec![]);
    for _ in 0..3 {
        assert_eq!(push(&client(&socket)).await, Answer::Accepted(None));
    }
    assert_eq!((link.connections(), link.requests()), (1, 3));
}

#[tokio::test]
async fn k8_1_a_connection_is_closed_after_its_answer_when_the_hub_names_no_idle_limit() {
    let folder = private_folder();
    let socket = folder.path().join("link.sock");
    let link = Link::at(&socket, None, vec![]);
    let client = client(&socket);
    for _ in 0..2 {
        assert_eq!(push(&client).await, Answer::Accepted(None));
    }
    assert_eq!((link.connections(), link.requests()), (2, 2));
}

#[tokio::test]
async fn k8_1_a_kept_connection_is_not_used_later_than_two_seconds_before_the_idle_limit() {
    let folder = private_folder();
    let socket = folder.path().join("link.sock");
    let link = Link::at(&socket, Some("timeout=3"), vec![]);
    let client = client(&socket);
    assert_eq!(push(&client).await, Answer::Accepted(None));
    tokio::time::sleep(Duration::from_millis(1100)).await;
    assert_eq!(push(&client).await, Answer::Accepted(None));
    assert_eq!((link.connections(), link.requests()), (2, 2));
}

#[tokio::test]
async fn k8_1_a_written_push_that_gets_no_answer_is_not_sent_again() {
    let folder = private_folder();
    let socket = folder.path().join("link.sock");
    let link = Link::at(
        &socket,
        Some("timeout=10"),
        vec![Then::Answer, Then::HangUp, Then::HangUp],
    );
    let client = client(&socket);
    assert_eq!(push(&client).await, Answer::Accepted(None));
    assert_eq!(push(&client).await, Answer::Failed(Cause::Network));
    assert_eq!(
        (link.connections(), link.requests()),
        (1, 2),
        "on the kept connection"
    );
    assert_eq!(push(&client).await, Answer::Failed(Cause::Network));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        (link.connections(), link.requests()),
        (2, 3),
        "on a new connection"
    );
}

#[tokio::test]
async fn k8_1_a_push_goes_on_a_new_connection_when_the_hub_closed_the_kept_one() {
    let folder = private_folder();
    let socket = folder.path().join("link.sock");
    let link = Link::at(&socket, Some("timeout=10"), vec![Then::AnswerAndClose]);
    let client = client(&socket);
    assert_eq!(push(&client).await, Answer::Accepted(None));
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(push(&client).await, Answer::Accepted(None));
    assert_eq!((link.connections(), link.requests()), (2, 2));
}

#[tokio::test]
async fn k8_1_at_most_two_connections_wait_for_the_next_request() {
    let folder = private_folder();
    let socket = folder.path().join("link.sock");
    let all = Arc::new(Barrier::new(3));
    let together = vec![Then::AnswerThird(all); 3];
    let link = Link::at(&socket, Some("timeout=10"), together);
    let client = client(&socket);
    for _ in 0..2 {
        // Three devices' tokens: the requests of one token wait for each other's turn.
        let (first, second, third) = tokio::join!(
            push_as(&client, 1),
            push_as(&client, 2),
            push_as(&client, 3)
        );
        assert_eq!(
            [first, second, third],
            [const { Answer::Accepted(None) }; 3]
        );
    }
    assert_eq!((link.connections(), link.requests()), (4, 6));
}
