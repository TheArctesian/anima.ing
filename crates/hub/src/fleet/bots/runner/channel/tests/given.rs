use std::sync::{Arc, Mutex, PoisonError};

use anima_runner_channel::{
    admission::Need,
    frame,
    message::{FromHub, decode_from_hub},
    proof::Token,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use tokio::{
    io::{DuplexStream, duplex},
    sync::oneshot,
    task::JoinHandle,
};

use super::super::{
    Link, Timing,
    session::{self, Ending},
};
use crate::{clock::Clock, ids::AgentAccountId};

/// The account whose sign-in [`start_frame`] holds, and a different one.
pub const ACCOUNT: &str = "0190a000-0000-7000-8000-00000000acc0";
pub const OTHER_ACCOUNT: &str = "0190a000-0000-7000-8000-00000000acc1";
pub const RUN: &str = "0193d1d8-0000-7000-8000-000000000001";
pub const OTHER_RUN: &str = "0193d1d8-0000-7000-8000-000000000002";
pub const SIGN_IN: &[u8] = br#"{"refresh":"sign-in-secret-bytes"}"#;
pub const GIT_TOKEN: &str = "ghs_gittokensecret";
pub const PROMPT: &str = "prompt-secret-instructions";

pub fn token(byte: u8) -> Token {
    Token::from_file_text(STANDARD.encode([byte; 32]).as_bytes()).expect("a token")
}

/// A clock that a test moves.
pub struct Stepped(Mutex<DateTime<Utc>>);

impl Stepped {
    pub fn at_start() -> Arc<Self> {
        Arc::new(Self(Mutex::new(
            DateTime::from_timestamp(1_800_000_000, 0).expect("a time"),
        )))
    }

    pub fn advance(&self, by: TimeDelta) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) += by;
    }
}

impl Clock for Stepped {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A runner played by the test at the other end of an admitted channel.
pub struct Peer {
    pub end: DuplexStream,
    pub link: Link,
    pub clock: Arc<Stepped>,
    pub served: JoinHandle<Ending>,
    pub replace: Option<oneshot::Sender<()>>,
}

impl Peer {
    /// A session that has taken its queue, so a start can go out at once.
    pub async fn admitted() -> Self {
        Self::admitted_with(Link::new(Need::PLACEHOLDER)).await
    }

    /// A session of `link`, which may hold what an earlier channel left.
    pub async fn admitted_with(link: Link) -> Self {
        let clock = Stepped::at_start();
        let (hub_end, end) = duplex(1 << 20);
        let (replace, replaced) = oneshot::channel();
        link.admitted(
            anima_runner_channel::message::Version::new("0.9.3").expect("a version"),
            clock.now(),
        );
        let timing = (Timing::K12, Arc::clone(&clock) as Arc<dyn Clock>);
        let served = tokio::spawn(session::serve(hub_end, link.clone(), timing, replaced));
        let mut peer = Self {
            end,
            link,
            clock,
            served,
            replace: Some(replace),
        };
        peer.settle().await;
        peer
    }

    pub async fn send(&mut self, value: &Value) {
        let bytes = serde_json::to_vec(value).expect("json");
        frame::write(&mut self.end, &bytes).await.expect("sent");
    }

    /// The next frame from the hub; `None` when the hub closed the channel.
    pub async fn receive(&mut self) -> Option<FromHub> {
        let body = frame::read(&mut self.end).await.ok().flatten()?;
        Some(decode_from_hub(&body).expect("the hub sends valid frames"))
    }

    /// Lets the session take each frame that waits.
    pub async fn settle(&mut self) {
        for _ in 0..16 {
            tokio::task::yield_now().await;
        }
    }

    pub async fn ended(self) -> Ending {
        self.served.await.expect("joined")
    }
}

/// The account that a word names.
pub fn account(id: &str) -> AgentAccountId {
    id.parse().expect("an account")
}

pub fn ready(runs: &[(&str, &str)]) -> Value {
    json!({
        "type": "ready", "protocol": 4, "runnerVersion": "0.9.3",
        "catalogue": [{"program": "claude_code", "version": "2.3.1"}, {"program": "codex", "version": "0.71.0"}],
        "installed": [{"program": "codex", "version": "0.71.0"}],
        "slots": 2,
        "limits": {"memoryMib": 2048, "processors": 1.0, "hostMemoryMib": 7820, "hostProcessors": 4, "freeDiskMib": 18000},
        "egress": "restricted",
        "runs": runs.iter().map(|(run, state)| json!({"run": run, "state": state, "lastSequence": 1})).collect::<Vec<_>>()
    })
}

pub fn start_frame(run: &str) -> anima_runner_channel::message::from_hub::Start {
    let value = json!({
        "type": "start", "run": run, "program": "codex", "kind": "bot_run", "access": "full",
        "prompt": PROMPT,
        "workspace": {"repository": "https://github.com/o/r.git", "base": "main", "branch": "bot/x"},
        "git": {"token": GIT_TOKEN, "expiresAt": "2027-01-01T00:00:00Z"},
        "signIn": {"account": ACCOUNT, "copy": 7, "form": "login_file", "bytes": STANDARD.encode(SIGN_IN)},
        "limits": {"seconds": 14400}
    });
    let Ok(FromHub::Start(start)) =
        anima_runner_channel::message::decode_from_hub(&serde_json::to_vec(&value).expect("json"))
    else {
        panic!("a start");
    };
    *start
}
