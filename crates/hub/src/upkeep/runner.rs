//! The channel to the runner of the hub (K12, TH215), served only when `ANIMA_RUNNER_SOCKET` is
//! set, with the task that keeps a keeper sign-in (TH218); one handle ends both. The runner token is read from its file here, once (SEC-004); a token that cannot be read
//! leaves the runner `DOWN` and the rest of the hub running. I/O edge: the logs hold fault words
//! only, never the token or a path of it (LOG-007).

use std::sync::Arc;

use anima_hub::{
    fleet::bots::runner::{
        channel::{
            Timing,
            listen::{self, EventLog, Listening},
        },
        refreshes::{self, Keeping},
    },
    schema::Dependencies,
};
use anima_runner_channel::{message::Version, proof::Token};
use tokio::task::JoinHandle;

/// Serves the socket of the runner when one is set.
pub fn spawn(dependencies: &Dependencies) -> Option<JoinHandle<()>> {
    let runner = dependencies.config.runner.as_ref()?;
    let Some(token) = read_token(&runner.token_file) else {
        tracing::warn!(
            job = "runner",
            fault = "token",
            "the runner token cannot be read; no runner serves"
        );
        return None;
    };
    let listener = listen::bind(&runner.socket)
        .inspect_err(|error| {
            let kind = error.kind();
            tracing::warn!(job = "runner", fault = "socket", ?kind, "no runner serves");
        })
        .ok()?;
    let hub_version = Version::new(env!("CARGO_PKG_VERSION"))?;
    let refusals = EventLog {
        db: dependencies.pool.clone(),
        bus: dependencies.bus.clone(),
        clock: dependencies.clock.clone(),
        hub_version: hub_version.clone(),
    };
    let listening = Listening {
        link: dependencies.runner.clone(),
        token,
        runner_uid: runner.uid,
        hub_version,
        timing: Timing::K12,
        clock: dependencies.clock.clone(),
        refusals: Arc::new(refusals),
    };
    let keeping = Keeping {
        db: dependencies.pool.clone(),
        vault: dependencies.vault.clone(),
        bus: dependencies.bus.clone(),
        clock: dependencies.clock.clone(),
    };
    let link = dependencies.runner.clone();
    let keeper = refreshes::serve(link.clone(), link.store_frames(), keeping);
    let socket = listen::serve(listener, Arc::new(listening));
    Some(tokio::spawn(async move {
        tokio::join!(socket, keeper);
    }))
}

/// The token from its file; the bytes of the file are wiped after the parse.
fn read_token(path: &std::path::Path) -> Option<Token> {
    let text = zeroize::Zeroizing::new(std::fs::read(path).ok()?);
    Token::from_file_text(&text).ok()
}
