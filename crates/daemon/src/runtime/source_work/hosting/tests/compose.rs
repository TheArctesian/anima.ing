//! Exercise the daemon claim, one-use file delivery and the authenticated owner socket.
use std::sync::atomic::AtomicBool;

use anima_applications_wire::Health;

use super::*;

/// The owner and the hub of one exchange of an apply.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ApplyFixture {
    Delivered,
    OlderConfigurationOwner,
    DropCompose,
    DropEnvironment,
    UnconfirmedVersion,
    StopInHealth,
    /// A program of version 0.13 that can cancel, and an item with no mark of an older hub.
    CancellingOwner,
    /// An item that the hub marked, and a program that does not answer the second probe (it was
    /// replaced): the hub took a cancel before it read the step `start`.
    ReplacedOwner,
}

/// The stop that the hub answers to `report`.
pub(super) fn stop_of(fixture: ApplyFixture, report: &Value) -> Option<Value> {
    let log = report["log"]["text"].as_str().unwrap_or_default();
    match fixture {
        ApplyFixture::StopInHealth if report["state"] == "finishing" => {
            Some(json!({"reason":"operator"}))
        }
        ApplyFixture::ReplacedOwner
            if report["state"] != "preparing" && !log.contains("step=pull_and_start") =>
        {
            Some(json!({"reason":"cancel"}))
        }
        _ => None,
    }
}

pub(super) const COMPOSE: &str = "services:\n  web:\n    image: example/web:1\n";
pub(super) const ENVIRONMENT: &str = "SYNTHETIC=yes\n";

#[tokio::test]
#[ignore = "requires a root-owned disposable Linux container with no applications socket"]
async fn dropping_a_consumed_file_fails_once_without_an_owner_apply() {
    let scenarios = [
        (ApplyFixture::DropCompose, &["compose_file"][..]),
        (
            ApplyFixture::DropEnvironment,
            &["compose_file", "environment_file"][..],
        ),
    ];
    for (fixture, expected) in scenarios {
        let (events, applications, _) = exchange(fixture).await;
        assert_eq!(requested_files(&events), expected);
        assert_eq!(
            applications, 0,
            "the daemon sent an applications-service apply"
        );
        let end = events.last().unwrap();
        assert_eq!(end["state"], "failed");
        assert_eq!(end["result"]["outcome"], "failed");
        // This work-route cause tells Hosting to request a fresh submission.
        assert_eq!(end["result"]["cause"], "secret_failed");
        for fetch in events.iter().filter(|event| event["purpose"].is_string()) {
            assert_eq!(end["id"], fetch["id"]);
            assert_eq!(end["attempt"], fetch["attempt"]);
        }
        assert!(
            events.iter().all(|event| event["state"] != "running"),
            "the daemon reported a start with an incomplete set of files"
        );
    }
}

#[tokio::test]
#[ignore = "requires a root-owned disposable Linux container with no applications socket"]
async fn a_complete_apply_reaches_the_owner_and_reports_the_health_phase() {
    let (events, applications, _) = exchange(ApplyFixture::Delivered).await;
    assert_eq!(
        requested_files(&events),
        ["compose_file", "environment_file"]
    );
    assert_eq!(applications, 1);
    let claim = events.first().unwrap();
    assert_eq!(claim["switch"], "off");
    assert_eq!(claim["graphicsProcessors"], "on", "as the owner answered");
    assert_eq!(claim["kinds"], json!(["host"]));
    assert_eq!(
        claim["types"],
        json!([
            "container_action",
            "application_apply",
            "application_back",
            "application_remove",
            "docker_prune",
            "adopted_apply"
        ])
    );
    let states: Vec<_> = events
        .iter()
        .filter_map(|event| event["state"].as_str())
        .collect();
    assert!(states.starts_with(&["preparing", "preparing", "running", "finishing"]));
    let end = events.last().unwrap();
    assert_eq!(end["state"], "done");
    assert_eq!(end["result"]["health"], "healthy");
}

#[tokio::test]
#[ignore = "requires a root-owned disposable Linux container with no applications socket"]
async fn apply_remains_available_when_the_owner_does_not_support_configuration() {
    let (events, applications, probe_closed) =
        exchange(ApplyFixture::OlderConfigurationOwner).await;
    assert_eq!(applications, 1);
    assert!(probe_closed);
    let end = events.last().unwrap();
    assert_eq!(end["state"], "done");
    assert_eq!(end["result"]["health"], "healthy");
    assert!(end.get("applicationConfiguration").is_none());
}

#[tokio::test]
#[ignore = "requires a root-owned disposable Linux container with no applications socket"]
async fn host_070_an_apply_with_no_mark_starts_plain_and_writes_no_step_start() {
    let (events, applications, _) = exchange(ApplyFixture::CancellingOwner).await;
    assert_eq!(applications, 1);
    let claim = events.first().unwrap();
    assert_eq!(claim["applicationApplyCancelV1"], true, "the claim says so");
    assert!(
        events
            .iter()
            .filter_map(|event| event["log"]["text"].as_str())
            .all(|text| !text.contains("step=start")),
        "an older hub refuses the step start"
    );
    assert_eq!(events.last().unwrap()["state"], "done");
}

#[tokio::test]
#[ignore = "requires a root-owned disposable Linux container with no applications socket"]
async fn host_070_a_marked_apply_that_starts_plain_writes_the_step_start_first() {
    let (events, applications, _) = exchange(ApplyFixture::ReplacedOwner).await;
    assert_eq!(applications, 1, "the program got the plain start");
    let step = |code: &str| {
        events
            .iter()
            .position(|event| {
                event["log"]["text"]
                    .as_str()
                    .is_some_and(|text| text.contains(&format!("step={code}\n")))
            })
            .unwrap()
    };
    assert!(
        step("pull_and_start") < step("start"),
        "the step start is in a later report, so a cancel before it still cancels"
    );
    assert_eq!(
        events.last().unwrap()["state"],
        "done",
        "the cancel is dropped"
    );
}

#[tokio::test]
#[ignore = "requires a root-owned disposable Linux container with no applications socket"]
async fn an_unconfirmed_owner_result_reaches_the_hub_as_orphan() {
    let (events, applications, _) = exchange(ApplyFixture::UnconfirmedVersion).await;
    assert_eq!(applications, 1);
    let end = events.last().unwrap();
    assert_eq!(end["state"], "failed");
    assert_eq!(end["result"]["cause"], "orphan");
}

#[tokio::test]
#[ignore = "requires a root-owned disposable Linux container with no applications socket"]
async fn a_stop_during_finishing_closes_the_owner_write_side_and_reports_stopped() {
    let (events, applications, owner_closed) = exchange(ApplyFixture::StopInHealth).await;
    assert_eq!(applications, 1);
    assert!(owner_closed);
    assert!(events.iter().any(|event| event["state"] == "finishing"));
    assert_eq!(events.last().unwrap()["state"], "stopped");
}

fn requested_files(events: &[Value]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|event| event["purpose"].as_str())
        .collect()
}

async fn exchange(fixture: ApplyFixture) -> (Vec<Value>, usize, bool) {
    let temp = tempfile::tempdir().unwrap();
    let home = Home::at(temp.path().join("daemon"));
    let origin = Origin::parse("https://example.invalid").unwrap();
    let device = Uuid::now_v7();
    let socket = Socket::bind();
    let invocations = Arc::new(AtomicUsize::new(0));
    let closed = Arc::new(AtomicBool::new(false));
    let server = tokio::spawn(serve(
        socket,
        (invocations.clone(), closed.clone()),
        fixture,
    ));
    let mut item = requested_apply();
    if fixture == ApplyFixture::OlderConfigurationOwner {
        item["applicationConfigurationV1"] = json!(true);
    }
    if fixture == ApplyFixture::ReplacedOwner {
        item["applicationApplyCancelV1"] = json!(true);
    }
    let (target, mut events) = hub(&home, (device, &origin), item, fixture).await;
    let mut hosting = Hosting::open(&home, &target).await.unwrap();

    let events = tokio::time::timeout(Duration::from_secs(5), async {
        let mut recorded = Vec::new();
        loop {
            claiming::poll(None, &target, Some(&mut hosting))
                .await
                .unwrap();
            while let Ok(event) = events.try_recv() {
                let terminal =
                    matches!(event["state"].as_str(), Some("done" | "failed" | "stopped"));
                recorded.push(event);
                if terminal {
                    return recorded;
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    server.abort();
    assert!(server.await.unwrap_err().is_cancelled());
    (
        events,
        invocations.load(Ordering::SeqCst),
        closed.load(Ordering::SeqCst),
    )
}

fn requested_apply() -> Value {
    use crate::model::fetch::hex;
    use sha2::{Digest as _, Sha256};
    json!({
        "id":Uuid::now_v7(), "type":"application_apply", "kind":"host", "attempt":1,
        "lease":{"until":until()}, "project":null, "secrets":["compose_file","environment_file"],
        "limits":{"seconds":120,"idleSeconds":0,"memoryBytes":0,"diskBytes":0,"orphanSeconds":0},
        "parameters":{"application":Uuid::now_v7(), "fileSha256":hex(&Sha256::digest(COMPOSE)),
            "environmentSha256":hex(&Sha256::digest(ENVIRONMENT)), "pull":true, "keep":0}
    })
}

async fn serve(
    socket: Socket,
    (invocations, closed): (Arc<AtomicUsize>, Arc<AtomicBool>),
    fixture: ApplyFixture,
) {
    while let Ok((stream, _)) = socket.listener.accept().await {
        tokio::spawn(one(stream, (invocations.clone(), closed.clone()), fixture));
    }
}

async fn one(
    mut stream: UnixStream,
    (invocations, closed): (Arc<AtomicUsize>, Arc<AtomicBool>),
    fixture: ApplyFixture,
) {
    let message: Message = read(&mut stream).await;
    match message.command {
        Command::Probe => write_reply(&mut stream, &Reply::Paired).await,
        Command::ProbeApply => write_reply(&mut stream, &Reply::ApplyAvailable).await,
        Command::ProbeConfigurationV1 => {
            assert!(fixture == ApplyFixture::OlderConfigurationOwner);
            // An older owner closes the probe connection without a recognized reply.
            closed.store(true, Ordering::SeqCst);
        }
        Command::ItemWithConfigurationV1 { .. } => {
            panic!("an older owner received a new work command")
        }
        Command::ProbeCancelV1 => probe_cancel(&mut stream, fixture).await,
        Command::PublicPorts => {
            write_reply(&mut stream, &Reply::PublicPorts { ports: Vec::new() }).await;
        }
        Command::Adopted => {
            let list = anima_applications_wire::AdoptedList::default();
            write_reply(&mut stream, &Reply::Adopted { list }).await;
        }
        Command::GraphicsProcessors => {
            write_reply(&mut stream, &Reply::GraphicsProcessors { on: true }).await;
        }
        Command::ProbeFollow | Command::Follow { .. } => {
            write_reply(
                &mut stream,
                &Reply::Refused {
                    cause: "type_unknown".to_owned(),
                },
            )
            .await;
        }
        Command::Item { json } => {
            let item: Value = serde_json::from_str(&json).unwrap();
            assert_eq!(item["type"], "application_apply");
            assert!(item.get("applicationConfigurationV1").is_none());
            assert!(item.get("applicationApplyCancelV1").is_none());
            invocations.fetch_add(1, Ordering::SeqCst);
            apply(&mut stream, &closed, fixture).await;
        }
    }
}

/// An owner of version 0.12 knows no cancel: it closes the probe (K10 Section 6.4.6).
async fn probe_cancel(stream: &mut UnixStream, fixture: ApplyFixture) {
    if fixture == ApplyFixture::CancellingOwner {
        write_reply(stream, &Reply::CancelV1Available).await;
    }
}

async fn apply(stream: &mut UnixStream, closed: &AtomicBool, fixture: ApplyFixture) {
    receive_and_start(stream).await;
    if fixture == ApplyFixture::UnconfirmedVersion {
        write_reply(
            stream,
            &Reply::Failed {
                cause: "orphan".to_owned(),
            },
        )
        .await;
        return;
    }
    write_reply(stream, &Reply::CheckingHealth).await;
    if fixture == ApplyFixture::StopInHealth {
        assert_eq!(stream.read(&mut [0; 1]).await.unwrap(), 0);
        closed.store(true, Ordering::SeqCst);
        return;
    }

    write_reply(
        stream,
        &Reply::Applied {
            health: Health::Healthy,
        },
    )
    .await;
}

async fn receive_and_start(stream: &mut UnixStream) {
    write_reply(stream, &Reply::NeedsFiles).await;
    for expected in [COMPOSE, ENVIRONMENT] {
        let length = stream.read_u32().await.unwrap() as usize;
        let mut bytes = vec![0_u8; length];
        stream.read_exact(&mut bytes).await.unwrap();
        assert_eq!(bytes, expected.as_bytes());
    }
    write_reply(stream, &Reply::Ready).await;
    assert!(matches!(read::<Decision>(stream).await, Decision::Start));
}
