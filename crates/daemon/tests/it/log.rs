use std::sync::{Arc, LazyLock, Mutex};

use anima_daemon::cli::{self, CliError};
use anima_daemon::config::home::Home;
use anima_daemon::config::origin::Origin;
use anima_daemon::hub::answer::Cause;
use anima_daemon::hub::enrolment::{EnrolError, Enrolment};
use anima_daemon::hub::{HubClient, TIMEOUT};
use anima_daemon::push::Event;
use anima_daemon::report;
use anima_daemon::runtime::RunError;
use anima_daemon::token_store::TokenStore;
use daemon_core::wire::{EnrolmentCode, RefusalCode};

use crate::fake_hub::{FakeHub, Reply};
use crate::kit::{at, points, rig, token};

const CODE: &str = "anima_enrol_AAAAAAAAAAAAAAAAAAAAAA";

/// Global, because a per-thread subscriber misses callsites that another test thread registered.
static LOG: LazyLock<Captured> = LazyLock::new(|| {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_env_filter(tracing_subscriber::EnvFilter::new("trace"))
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("the only global subscriber");
    captured
});

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Captured {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().expect("lock")).into_owned()
    }
}

impl std::io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("lock").extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn log_007_trace_logs_hold_no_token_and_no_code() {
    LazyLock::force(&LOG);
    let renewed_before = LOG.text().matches("renewed").count();
    let hub = FakeHub::start().await;
    let enrolled = serde_json::json!({
        "device": "00000000-0000-0000-0000-0000000000d1", "deviceName": "pop-os",
        "token": token(3).expose(), "expiresAt": "2027-11-08T10:00:00Z",
    });
    hub.queue_enrol(Reply::json(200, &enrolled.to_string()));
    let dir = tempfile::tempdir().expect("a folder");
    let home = Home::at(dir.path().join("daemon"));
    let store = TokenStore::open(&home);
    let client = HubClient::new(hub.url.clone(), TIMEOUT).expect("a client");
    Enrolment {
        hub: &client,
        origin: Origin::parse("https://hub.example").expect("origin"),
        home: &home,
        store: &store,
        now: at(0),
    }
    .spend(EnrolmentCode::parse(CODE).expect("code"))
    .await
    .expect("enrolled");
    let mut rig = rig(&hub, 1, chrono::TimeDelta::days(10));
    hub.queue_push([
        Reply::refuse(RefusalCode::Unavailable),
        Reply::refuse(RefusalCode::TokenRefused),
    ]);
    hub.queue_renew(Reply::json(
        200,
        &format!(
            r#"{{"token":"{}","expiresAt":"2027-11-08T10:00:00Z"}}"#,
            token(9).expose()
        ),
    ));
    for point in points(1, 3) {
        rig.pusher.accept(Event::Point(point));
    }
    for round in 0..4 {
        rig.pusher.push_due(at(40 + round * 700)).await;
    }
    let text = LOG.text();
    assert!(
        text.matches("renewed").count() > renewed_before,
        "the renewal was logged: {text}"
    );
    assert!(!text.contains("anima_daemon_"), "a token reached the log");
    assert!(!text.contains("anima_enrol_"), "a code reached the log");
}

#[test]
fn log_007_no_error_message_holds_a_token_or_a_code() {
    let mut messages = vec![
        EnrolError::Refused.to_string(),
        EnrolError::Failed(Cause::Network).to_string(),
        EnrolError::Failed(Cause::Status(401)).to_string(),
        RunError::NotEnrolled.to_string(),
        RunError::SamplingStopped.to_string(),
        RunError::OriginMismatch.to_string(),
        CliError::Usage.to_string(),
        CliError::NotACode.to_string(),
    ];
    for cause in [
        Cause::Network,
        Cause::Timeout,
        Cause::Status(500),
        Cause::Unreadable,
    ] {
        messages.push(cause.to_string());
    }
    let Err(bad) = cli::parse(["enrol".to_owned(), format!("{CODE}x")]) else {
        panic!("a malformed code is refused");
    };
    messages.push(bad.to_string());
    for message in messages {
        assert!(!message.contains(CODE), "{message}");
        assert!(!message.contains(token(1).expose()), "{message}");
    }
}

#[tokio::test]
async fn met_014_the_log_tells_a_panicked_sampler_from_one_that_returned() {
    LazyLock::force(&LOG);
    let panicked_before = LOG.text().matches("its task panicked").count();
    let returned_before = LOG
        .text()
        .matches("before the daemon was told to stop")
        .count();
    let panicked = tokio::spawn(async { panic!("sampling broke") }).await;
    report::sampling_ended(&panicked);
    let text = LOG.text();
    assert_eq!(
        text.matches("its task panicked").count(),
        panicked_before + 1
    );
    assert_eq!(
        text.matches("before the daemon was told to stop").count(),
        returned_before,
        "a panic is not logged as a return"
    );
    report::sampling_ended(&Ok(()));
    assert_eq!(
        LOG.text()
            .matches("before the daemon was told to stop")
            .count(),
        returned_before + 1
    );
}

#[tokio::test]
async fn thr_149_trace_logs_hold_no_address_and_no_profile_of_an_account() {
    use anima_daemon::sampling::agent_usage::{ProgramAccount, UsageReport};
    use daemon_core::agent_usage::account::ProfileHandle;
    use daemon_core::agent_usage::{Source, UsageState};

    const ADDRESS: &str = "person-e4c1@example.com";
    LazyLock::force(&LOG);
    let hub = FakeHub::start().await;
    // The hub takes the handle of a profile too (OD-E37).
    let salt = concat!(
        r#"{"accountSalt":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=","#,
        r#""accountProfiles":true,"profileHandles":true}"#
    );
    hub.queue_push([
        Reply::json(200, salt),
        Reply::refuse(RefusalCode::Unavailable),
        Reply::json(200, salt),
    ]);
    let mut rig = rig(&hub, 1, chrono::TimeDelta::days(10));
    let facts = serde_json::from_value(serde_json::json!({
        "id": "user-e4c1", "name": ADDRESS, "plan": "pro",
        "limits": [{ "window": "300 min", "used_percent": 35, "resets_at": null, "reached": false }]
    }))
    .expect("facts");
    rig.pusher.accept(Event::AgentUsage(UsageReport {
        state: UsageState::Reading,
        session_days: Vec::new(),
        accounts: Some(vec![ProgramAccount {
            source: Source::Codex,
            facts,
            profile: ProfileHandle::parse("handle-e4c1"),
        }]),
    }));
    for round in 0..4 {
        // Each push carries new points, so each round has a batch to send.
        for point in points(round * 70 + 1, 2) {
            rig.pusher.accept(Event::Point(point));
        }
        rig.pusher.push_due(at(40 + round * 700)).await;
    }
    let sent = hub
        .seen("push")
        .iter()
        .any(|seen| seen.body.to_string().contains(ADDRESS));
    assert!(sent, "the address went to the hub");
    let handle = hub
        .seen("push")
        .iter()
        .any(|seen| seen.body.to_string().contains("handle-e4c1"));
    assert!(handle, "the handle went to the hub");
    assert!(
        !LOG.text().contains("person-e4c1"),
        "an address reached the log"
    );
    assert!(
        !LOG.text().contains("handle-e4c1"),
        "a handle reached the log"
    );
}
