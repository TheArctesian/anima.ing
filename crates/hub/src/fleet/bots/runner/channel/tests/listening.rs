use std::{
    os::unix::fs::PermissionsExt as _,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use anima_runner_channel::{
    admission::Need,
    frame,
    handshake::{self, Distrust, Refusal},
    message::Version,
};
use async_trait::async_trait;
use tokio::{net::UnixStream, time::timeout};

use super::{
    super::{
        Link, Timing,
        listen::{self, Listening, Refusals},
        record::RunnerState,
    },
    given,
};
use crate::clock::SystemClock;

#[derive(Default)]
struct Recorded(Mutex<Vec<String>>);

#[async_trait]
impl Refusals for Recorded {
    async fn refused(&self, refusal: &Refusal, runner: Option<&Version>) {
        let hub = Version::new("0.9.3").expect("a version");
        let message = listen::refusal_message(refusal, runner, &hub);
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(message);
    }
}

impl Recorded {
    fn causes(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

const QUICK: Timing = Timing {
    handshake: Duration::from_millis(500),
    refused_pause: Duration::from_millis(20),
    ping_every: Duration::from_secs(15),
    silent_limit: Duration::from_secs(45),
};

struct Served {
    _folder: tempfile::TempDir,
    path: std::path::PathBuf,
    link: Link,
    refusals: Arc<Recorded>,
}

fn serve(runner_uid: u32) -> Served {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("runner.sock");
    let listener = listen::bind(&path).expect("bound");
    let link = Link::new(Need::PLACEHOLDER);
    let refusals = Arc::new(Recorded::default());
    let listening = Listening {
        link: link.clone(),
        token: given::token(1),
        runner_uid,
        hub_version: Version::new("0.9.3").expect("a version"),
        timing: QUICK,
        clock: Arc::new(SystemClock),
        refusals: Arc::clone(&refusals) as Arc<dyn Refusals>,
    };
    tokio::spawn(listen::serve(listener, Arc::new(listening)));
    Served {
        _folder: folder,
        path,
        link,
        refusals,
    }
}

fn me() -> u32 {
    rustix::process::geteuid().as_raw()
}

async fn wait_for(mut done: impl FnMut() -> bool) {
    timeout(Duration::from_secs(5), async {
        while !done() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("in time");
}

#[tokio::test]
async fn k12_4_1_the_socket_has_mode_0660_and_replaces_an_old_socket_only() {
    let served = serve(me());
    let mode = std::fs::metadata(&served.path)
        .expect("a socket")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o660);
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("runner.sock");
    std::fs::write(&file, b"not a socket").expect("written");
    assert!(
        listen::bind(&file).is_err(),
        "a file that is not a socket stays"
    );
}

#[tokio::test]
async fn k12_4_2_the_runner_user_with_the_token_is_admitted() {
    let served = serve(me());
    let mut stream = UnixStream::connect(&served.path).await.expect("connected");
    let runner = Version::new("0.9.3").expect("a version");
    let hub = handshake::prove(&mut stream, &given::token(1), &runner).await;
    assert_eq!(
        hub.map(|version| version.as_str().to_owned()),
        Ok("0.9.3".to_owned())
    );
    frame::write(
        &mut stream,
        &serde_json::to_vec(&given::ready(&[])).expect("json"),
    )
    .await
    .expect("sent");
    wait_for(|| served.link.view().state == RunnerState::Ready).await;
    assert_eq!(served.refusals.causes(), Vec::<String>::new());
}

#[tokio::test]
async fn k12_4_2_a_peer_of_a_different_user_is_closed_with_no_byte() {
    let served = serve(me() + 1);
    let mut stream = UnixStream::connect(&served.path).await.expect("connected");
    let read = timeout(Duration::from_secs(5), frame::read(&mut stream))
        .await
        .expect("in time");
    assert_eq!(
        read.map(|body| body.is_none()),
        Ok(true),
        "closed before any frame"
    );
    wait_for(|| !served.refusals.causes().is_empty()).await;
    assert!(served.refusals.causes()[0].starts_with("runner.refused: peer"));
    assert_eq!(served.link.view().state, RunnerState::Down);
}

#[tokio::test]
async fn k12_4_2_a_wrong_proof_is_refused_and_recorded() {
    let served = serve(me());
    let mut stream = UnixStream::connect(&served.path).await.expect("connected");
    let runner = Version::new("0.9.3").expect("a version");
    let distrust = handshake::prove(&mut stream, &given::token(2), &runner).await;
    assert_eq!(
        distrust.err(),
        Some(Distrust::Malformed),
        "no welcome for a wrong proof"
    );
    wait_for(|| !served.refusals.causes().is_empty()).await;
    let causes = served.refusals.causes();
    assert!(causes[0].starts_with("runner.refused: proof"), "{causes:?}");
}

#[tokio::test]
async fn k12_4_3_a_connection_that_does_not_prove_itself_in_time_is_ended() {
    let served = serve(me());
    let mut idle = UnixStream::connect(&served.path).await.expect("connected");
    frame::read(&mut idle)
        .await
        .expect("read")
        .expect("the hello");
    wait_for(|| !served.refusals.causes().is_empty()).await;
    assert!(served.refusals.causes()[0].starts_with("runner.refused: malformed"));
    let after = timeout(Duration::from_secs(5), frame::read(&mut idle))
        .await
        .expect("in time");
    assert!(matches!(after, Ok(None) | Err(_)), "the hub closed it");
}

#[tokio::test]
async fn k12_4_3_a_newer_runner_ends_the_channel_of_the_one_before() {
    let served = serve(me());
    let runner = Version::new("0.9.3").expect("a version");
    let mut first = UnixStream::connect(&served.path).await.expect("connected");
    handshake::prove(&mut first, &given::token(1), &runner)
        .await
        .expect("admitted");
    let mut second = UnixStream::connect(&served.path).await.expect("connected");
    handshake::prove(&mut second, &given::token(1), &runner)
        .await
        .expect("admitted");
    let ended = timeout(Duration::from_secs(5), frame::read(&mut first))
        .await
        .expect("in time");
    assert!(
        matches!(ended, Ok(None) | Err(_)),
        "the first channel ended"
    );
}

#[test]
fn k12_11_the_event_of_a_refused_protocol_names_both_versions_and_no_more() {
    let refusal = Refusal::Protocol {
        version: Version::new("2.0.0").expect("v"),
        protocol: 2,
    };
    let hub = Version::new("0.9.3").expect("v");
    let message = listen::refusal_message(&refusal, Some(&Version::new("2.0.0").expect("v")), &hub);
    assert_eq!(
        message,
        "runner.refused: protocol (runner 2.0.0 protocol 2, hub 0.9.3 protocol 1)"
    );
}
