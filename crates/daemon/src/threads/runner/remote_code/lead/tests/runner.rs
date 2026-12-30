//! What the runner itself decides for a lead: which copy of a program may lead, which start gets
//! a credential, and which thread may send a call.

use std::path::PathBuf;

use agent_threads::control::RunState;
use tokio::net::{UnixListener, UnixStream};

use super::*;
use crate::config::home::Home;
use crate::remote_code::{
    launch::{Reservation, launch_fixture},
    policy::Refusal,
};
use crate::threads::runner::remote_code::Event;
use crate::threads::runner::{Runner, serving, thread::Thread};
use crate::threads::thread_mcp::LEAD;
use crate::threads::{holder, link::HolderLink};

pub(super) struct Kit {
    dir: tempfile::TempDir,
    pub(super) home: Home,
    pub(super) runner: Runner,
    pub(super) saved: Reservation,
    /// A new link of the runner waits here, as at a holder that is busy.
    _listener: UnixListener,
    _holder: UnixStream,
}

/// A runner whose holder is a socket of the test, and the reservation of a lead in `program`.
pub(super) async fn kit(program: Program, tools: Option<ThreadTools>) -> Kit {
    let (dir, home, mut claim, device) = launch_fixture();
    claim.parameters.program = program;
    claim.parameters.tools = tools;
    let hub = crate::config::origin::Origin::default_hub();
    let saved = Store::at(&home).reserve((device, &hub), &claim);
    let threads = crate::threads::link::folder(home.dir());
    std::fs::create_dir_all(&threads).expect("the folder of the threads");
    let private = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(&threads, private).expect("private");
    let socket = threads.join(holder::SOCKET);
    let listener = UnixListener::bind(&socket).expect("the socket of the holder");
    let private = std::fs::Permissions::from_mode(0o600);
    std::fs::set_permissions(&socket, private).expect("private");
    let link = HolderLink::connect(&threads).await.expect("a link");
    let (peer, _) = listener.accept().await.expect("the runner");
    let mut runner = serving::tests::fixture(&threads, link);
    runner.remote.lead.broker = Some(Broker::bind(&threads, &LEAD).expect("a broker"));
    Kit {
        dir,
        home,
        runner,
        saved: saved.expect("reserved"),
        _listener: listener,
        _holder: peer,
    }
}

impl Kit {
    /// The answer of the adapter to one call with the credential at `path`.
    async fn ask(&mut self, path: &Path) -> Value {
        let asked = adapt(path, vec![call(TOOL, &json!({}))]);
        tokio::pin!(asked);
        loop {
            let broker = self.runner.remote.lead.broker.as_mut().expect("a broker");
            let request = tokio::select! {
                replies = &mut asked => return replies[0].clone(),
                request = broker.next() => request.expect("a call"),
            };
            self.runner.answer_lead_mcp(request);
        }
    }

    /// Puts a made Codex of `version` first in the search of the runner.
    fn codex(&mut self, version: &str) {
        let bin = self.dir.path().join(format!("bin-{version}"));
        std::fs::create_dir(&bin).expect("a folder");
        let made = bin.join("codex");
        let text = format!("#!/bin/sh\necho 'codex-cli {version}'\n");
        std::fs::write(&made, text).expect("a program");
        let run = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(&made, run).expect("runs");
        let path = format!("{}:/usr/bin:/bin", bin.display());
        self.runner.env.retain(|(name, _)| name != "PATH");
        self.runner.env.push(("PATH".to_owned(), path));
    }
}

#[tokio::test]
async fn wks_015_codex_leads_only_when_its_copy_said_a_proved_version() {
    let mut kit = kit(Program::Codex, Some(ThreadTools::Workstream)).await;
    let mut events = kit.runner.remote.open();
    let refused = Err(Refusal::ProgramNotPermitted);
    for (version, expected) in [("0.177.5", refused), ("0.177.4", Ok(()))] {
        kit.codex(version);
        let asks = kit.runner.may_lead(&kit.saved);
        assert_eq!(asks, None, "the launch waits for {version}");
        let Some(Event::LeadVersion {
            request, answers, ..
        }) = events.recv().await
        else {
            panic!("the copy did not answer");
        };
        assert!(request == *kit.saved.request());
        kit.runner.silence.keep(&answers);
        assert_eq!(kit.runner.may_lead(&kit.saved), Some(expected), "{version}");
    }
}

#[tokio::test]
async fn wks_015_a_runner_that_cannot_give_the_tools_refuses_a_lead_and_no_other_start() {
    let mut lead = kit(Program::ClaudeCode, Some(ThreadTools::Workstream)).await;
    assert_eq!(lead.runner.may_lead(&lead.saved), Some(Ok(())));
    lead.runner.remote.lead.close();
    let refused = Some(Err(Refusal::ProgramNotPermitted));
    assert_eq!(lead.runner.may_lead(&lead.saved), refused);
    let mut ordinary = kit(Program::Codex, None).await;
    ordinary.runner.remote.lead.close();
    assert_eq!(ordinary.runner.may_lead(&ordinary.saved), Some(Ok(())));
}

#[tokio::test]
async fn wks_015_only_a_lead_gets_a_credential() {
    let mut kit = kit(Program::ClaudeCode, None).await;
    let thread = kit.saved.request().runner;
    let given = kit.runner.lead_config(thread, kit.saved.parameters());
    assert_eq!(given, Ok(None::<PathBuf>));
    assert!(kit.runner.lead_server(thread, kit.saved.parameters()));
    let folder = kit.runner.dir.join("lead-credentials");
    let made = std::fs::read_dir(folder).expect("the folder");
    assert_eq!(made.count(), 0);
}

#[tokio::test]
async fn wks_014_only_a_thread_that_runs_sends_a_call() {
    let mut kit = kit(Program::ClaudeCode, Some(ThreadTools::Workstream)).await;
    let thread = kit.saved.request().runner;
    let path = kit
        .runner
        .remote
        .lead
        .codex_server(thread, Path::new(bench::ADAPTER))
        .map(|server| bench::credential_of(server.as_object().expect("one server")))
        .expect("a credential");
    assert_eq!(words(&kit.ask(&path).await), (UNAVAILABLE, true));
    let mut row = crate::threads::runner::tests::row(Program::ClaudeCode);
    row.id = thread;
    kit.runner
        .threads
        .insert(thread, Thread::new(row, None, None));
    // This computer is not enrolled in the test, so a call that may go out gets no answer.
    assert_eq!(words(&kit.ask(&path).await), (NO_ANSWER, true));
    let running = kit.runner.threads.get_mut(&thread).expect("the thread");
    running.row.state = RunState::Stopped;
    assert_eq!(words(&kit.ask(&path).await), (UNAVAILABLE, true));
}
