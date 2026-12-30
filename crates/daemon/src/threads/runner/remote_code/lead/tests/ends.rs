//! The end of a credential, driven by what really ends it: the holder is lost, the program ends, or
//! the holder refuses the launch. Afterwards no call with the credential, or with a copy of it,
//! reaches the hub.

use std::path::PathBuf;
use std::time::Duration;

use super::bench::Hub;
use super::runner::{Kit, kit};
use super::*;
use crate::config::{Config, origin::Origin};
use crate::remote_code::delivery::Delivery;
use crate::threads::runner::thread::Thread;
use crate::threads::wire::{Event, Exit, VERSION};

struct Running {
    kit: Kit,
    thread: Uuid,
    path: PathBuf,
    token: Vec<u8>,
    hub: Hub,
    url: String,
}

/// A lead whose thread runs and whose credential reached the hub once.
async fn running() -> Running {
    let mut kit = kit(Program::ClaudeCode, Some(ThreadTools::Workstream)).await;
    let thread = kit.saved.request().runner;
    let server = (kit.runner.remote.lead).codex_server(thread, Path::new(bench::ADAPTER));
    let server = server.expect("a server");
    let path = bench::credential_of(server.as_object().expect("one server"));
    let mut row = crate::threads::runner::tests::row(Program::ClaudeCode);
    row.id = thread;
    let row = Thread::new(row, None, None);
    kit.runner.threads.insert(thread, row);
    let hub = Hub::default();
    let mut lead = Running {
        kit,
        thread,
        token: std::fs::read(&path).expect("the credential"),
        path,
        url: hub.clone().serve().await,
        hub,
    };
    let path = lead.path.clone();
    assert_eq!(words(&lead.ask(&path).await), ("done", false));
    assert_eq!(lead.hub.seen().len(), 1);
    lead
}

impl Running {
    /// The answer to one call with the credential at `path`. Each call that the broker lets
    /// through goes to the hub, so only the credential can stop it.
    async fn ask(&mut self, path: &Path) -> Value {
        let asked = adapt(path, vec![call(TOOL, &json!({}))]);
        tokio::pin!(asked);
        let config = Config {
            hub: Origin::default_hub(),
            device: self.kit.saved.request().device,
            device_name: "fixture".to_owned(),
        };
        loop {
            let lead = &mut self.kit.runner.remote.lead;
            let request = tokio::select! {
                replies = &mut asked => return replies[0].clone(),
                request = lead.broker.as_mut().expect("a broker").next() => request.expect("a call"),
            };
            let delivery = Delivery::at(&self.kit.home, config.clone(), &self.url, bench::LIMIT);
            lead.relay(request, std::future::ready(Some(delivery)));
        }
    }

    async fn has_ended(mut self) {
        let copy = self.path.with_file_name("copy");
        plant(&copy, &self.token);
        for path in [self.path.clone(), copy] {
            assert_eq!(words(&self.ask(&path).await), (UNAVAILABLE, true));
        }
        assert_eq!(self.hub.seen().len(), 1, "nothing more went to the hub");
    }
}

#[tokio::test]
async fn wks_014_a_lost_holder_ends_the_credentials_of_the_leads() {
    let mut lead = running().await;
    tokio::time::timeout(Duration::from_secs(30), lead.kit.runner.reconnect())
        .await
        .expect("a new link");
    lead.has_ended().await;
}

#[tokio::test]
async fn wks_014_the_end_of_the_program_ends_the_credential_of_its_lead() {
    let mut lead = running().await;
    let exit = Exit {
        code: Some(0),
        signal: None,
    };
    let thread = lead.thread.to_string();
    let ended = Event::Exited { thread, exit };
    lead.kit.runner.holder_event(ended).await;
    lead.has_ended().await;
}

#[tokio::test]
async fn wks_014_a_thread_that_the_holder_does_not_hold_ends_its_credential() {
    let mut lead = running().await;
    let hello = Event::Hello {
        version: VERSION,
        threads: Vec::new(),
        build: None,
        git_read_roots: None,
    };
    lead.kit.runner.holder_event(hello).await;
    lead.has_ended().await;
}

#[tokio::test]
async fn wks_015_a_launch_that_the_holder_refuses_ends_its_credential() {
    let mut lead = running().await;
    lead.kit.runner.remote.active = Some(*lead.kit.saved.request());
    lead.kit.runner.remote_holder(r#"{"op":"refused"}"#).await;
    assert!(!lead.kit.runner.threads.contains_key(&lead.thread));
    lead.has_ended().await;
}
