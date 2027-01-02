//! The hub on a real port, a runner that the test plays, and a client that signs the hub in.

use std::{sync::Arc, time::Duration};

use anima_hub::{
    clock::FixedClock,
    fleet::bots::runner::channel::{
        Link, Timing,
        listen::{self, Listening},
    },
};
use anima_runner_channel::{admission::Need, frame, handshake};
use async_graphql::futures_util::SinkExt as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::UnixStream;
use tokio_tungstenite::tungstenite::Message;

use super::super::{
    Bots,
    runner::{Silent, bots_with, token, version},
};
use crate::{
    browser::socket::{Served, Socket, ack, init, open, receive, serve},
    hub::start,
};

const SUBSCRIBE: &str = "subscription($program: AgentThreadLaunchProgram!, $account: ID, \
    $label: String) { hubAgentSignIn(program: $program, account: $account, label: $label) { session state url code expiresAt } }";
pub(super) const REPLY: &str = "mutation($session: ID!, $code: String!) { \
    replyHubAgentSignIn(session: $session, code: $code) }";

/// The hub on a real port, and the end of its channel that the test plays.
pub(super) struct Stage {
    pub(super) bots: Bots,
    served: Served,
    pub(super) runner: UnixStream,
    _folder: tempfile::TempDir,
}

impl Stage {
    pub(super) async fn new(pool: &PgPool) -> Self {
        let link = Link::new(Need::PLACEHOLDER);
        let bots = bots_with(pool, link.clone()).await;
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("runner.sock");
        let listening = Listening {
            link: link.clone(),
            token: token(),
            runner_uid: rustix::process::getuid().as_raw(),
            hub_version: version(),
            timing: Timing::K12,
            clock: Arc::new(FixedClock(start())),
            refusals: Arc::new(Silent),
        };
        let listener = listen::bind(&path).expect("bound");
        tokio::spawn(listen::serve(listener, Arc::new(listening)));
        let mut runner = UnixStream::connect(&path).await.expect("connected");
        handshake::prove(&mut runner, &token(), &version())
            .await
            .expect("the hub proves itself");
        let served = serve(bots.hub.app()).await;
        let mut stage = Self {
            bots,
            served,
            runner,
            _folder: folder,
        };
        stage
            .says(json!({
                "type": "ready", "protocol": 4, "runnerVersion": "0.9.3", "catalogue": [],
                "installed": [], "slots": 2, "egress": "restricted", "runs": [],
                "limits": {"memoryMib": 4096, "processors": 2.0, "hostMemoryMib": 7820,
                    "hostProcessors": 4, "freeDiskMib": 18000},
            }))
            .await;
        while link.view().slots != 2 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        stage
    }

    pub(super) async fn says(&mut self, message: Value) {
        frame::write(
            &mut self.runner,
            &serde_json::to_vec(&message).expect("json"),
        )
        .await
        .expect("sent");
    }

    /// The next message of the hub to the runner, but a ping.
    pub(super) async fn hears(&mut self) -> Value {
        loop {
            let read = tokio::time::timeout(Duration::from_secs(10), frame::read(&mut self.runner));
            let bytes = read.await.expect("in time").expect("read").expect("open");
            let message: Value = serde_json::from_slice(&bytes).expect("json");
            if message["type"] != "ping" {
                return message;
            }
        }
    }

    pub(super) async fn subscribe(&self, token: &str, program: &str) -> Socket {
        self.subscribe_with(token, json!({ "program": program }))
            .await
    }

    /// As [`Self::subscribe`], with the variables `program`, `account` and `label`.
    pub(super) async fn subscribe_with(&self, token: &str, variables: Value) -> Socket {
        let mut socket = open(self.served.addr, &[]).await;
        let payload = json!({ "authorization": format!("Bearer {token}") });
        assert_eq!(init(&mut socket, payload).await, Ok(ack()));
        let subscribe = json!({ "id": "1", "type": "subscribe", "payload": {
            "query": SUBSCRIBE, "variables": variables } });
        socket
            .send(Message::text(subscribe.to_string()))
            .await
            .expect("sent");
        socket
    }

    /// A sign-in of `program` that the person of the app opened, and its session.
    pub(super) async fn opened(&mut self, program: &str) -> (Socket, String) {
        self.opened_with(json!({ "program": program })).await
    }

    /// As [`Self::opened`], with the variables of [`Self::subscribe_with`].
    pub(super) async fn opened_with(&mut self, variables: Value) -> (Socket, String) {
        let program = variables["program"].clone();
        let token = self.bots.token.clone();
        let mut socket = self.subscribe_with(&token, variables).await;
        let first = step(&mut socket).await;
        assert_eq!(first["state"], "STARTING", "{first}");
        assert_eq!(first["expiresAt"], "2030-05-05T12:10:00+00:00", "{first}");
        let login = self.hears().await;
        assert_eq!(login["type"], "login", "{login}");
        assert_eq!(login["program"], program);
        assert_eq!(login["login"], first["session"]);
        let session = first["session"].as_str().expect("a session").to_owned();
        (socket, session)
    }

    pub(super) async fn reply(&self, token: &str, session: &str, code: &str) -> Value {
        let variables = json!({ "session": session, "code": code });
        self.bots.hub.post(Some(token), REPLY, variables).await
    }
}

pub(super) async fn step(socket: &mut Socket) -> Value {
    loop {
        let message = receive(socket).await.expect("an open socket");
        if message["type"] == "ping" {
            continue;
        }
        let step = message["payload"]["data"]["hubAgentSignIn"].clone();
        assert!(step.is_object(), "{message}");
        return step;
    }
}

/// The code of the one error that a subscription gives.
pub(super) async fn refusal(mut socket: Socket) -> String {
    let message = receive(&mut socket).await.expect("an answer");
    let payload = &message["payload"];
    let error = payload["errors"].get(0).unwrap_or(&payload[0]);
    let code = error["extensions"]["code"].as_str();
    code.unwrap_or_else(|| panic!("no code: {message}"))
        .to_owned()
}
