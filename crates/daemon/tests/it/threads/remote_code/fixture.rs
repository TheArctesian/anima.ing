use anima_daemon::config::home::Home;
use rustix::process::Signal;

use super::super::runner::{Client, Kit};
use super::{
    Arc, CLAUDE, Claim, Hub, Launch, Mutex, PROJECT, PathBuf, Router, commands, dispatch, evidence,
    json, k8, post, private_file, protected, publication, report_work,
};

pub(super) struct RemoteKit {
    authority: protected::Protected,
    kit: Kit,
}

impl RemoteKit {
    pub(super) async fn restart(&self) {
        let old = self.authority.process(protected::Role::Daemon).await;
        old.signal(Signal::TERM);
        tokio::time::timeout(std::time::Duration::from_secs(20), async {
            loop {
                if self
                    .authority
                    .process_now(protected::Role::Daemon)
                    .is_some_and(|new| new.id() != old.id())
                {
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_millis(40)).await;
            }
        })
        .await
        .expect("the supervisor should restart its daemon role");
    }

    pub(super) async fn holder(&self) -> protected::RoleProcess {
        self.authority.process(protected::Role::Holder).await
    }

    pub(super) async fn client(&self) -> Client {
        self.kit.client().await
    }

    /// The credential of the tools of its tree of the one agent that runs.
    pub(super) fn credential(&self) -> PathBuf {
        let folder = std::fs::read_dir(self.kit.threads().join("tree-credentials")).unwrap();
        let mut files = folder.map(|file| file.unwrap().path());
        files
            .find(|file| {
                let name = file.file_name().unwrap().to_string_lossy();
                name.starts_with("root-")
            })
            .expect("a credential")
    }

    pub(super) fn program(&self, name: &str) -> PathBuf {
        self.kit.path("bin").join(name)
    }
}

type Fixture = (RemoteKit, Home, PathBuf, Hub, tokio::task::JoinHandle<()>);

pub(super) async fn fixture(grant: Option<Arc<super::races::DispatchGate>>) -> Fixture {
    fixture_with_options(grant, publication::Replies::Normal, None, None).await
}

pub(super) async fn fixture_with_publication(replies: publication::Replies) -> Fixture {
    fixture_with_options(None, replies, None, None).await
}

pub(super) async fn fixture_with_options(
    grant: Option<Arc<super::races::DispatchGate>>,
    replies: publication::Replies,
    poll_gate: Option<Arc<commands::PollGate>>,
    renewal: Option<Arc<k8::Renewal>>,
) -> Fixture {
    fixture_from(
        Setup {
            grant,
            replies,
            poll_gate,
            renewal,
        },
        Continued::none(),
    )
    .await
}

struct Setup {
    grant: Option<Arc<super::races::DispatchGate>>,
    replies: publication::Replies,
    poll_gate: Option<Arc<commands::PollGate>>,
    renewal: Option<Arc<k8::Renewal>>,
}

/// A start that continues a session (TH209): the made Claude Code, the members that the claim
/// adds to `parameters`, and the session file of Claude Code that the home folder holds, if any.
pub(super) struct Continued {
    pub(super) claude: &'static str,
    pub(super) parameters: serde_json::Value,
    pub(super) listed: Option<&'static str>,
    /// The switch "takes work" of USE-004; off writes its file before the daemon starts.
    pub(super) takes_work: bool,
}

impl Continued {
    fn none() -> Self {
        Self {
            claude: CLAUDE,
            parameters: json!({}),
            listed: None,
            takes_work: true,
        }
    }
}

impl Continued {
    /// The session file and the switch of this machine, before the daemon starts.
    fn prepare(&self, person: &std::path::Path, home: &Home, folder: &std::path::Path) {
        if let Some(session) = self.listed {
            list_session(person, folder, session);
        }
        if !self.takes_work {
            private_file::write(home.dir(), "work-switch", b"off\n").unwrap();
        }
    }
}

/// The fixture for a start that continues a session, as the hub sends it after TH208.
pub(super) async fn fixture_continuing(continued: Continued) -> Fixture {
    let setup = Setup {
        grant: None,
        replies: publication::Replies::Normal,
        poll_gate: None,
        renewal: None,
    };
    fixture_from(setup, continued).await
}

/// The login shell of the kit finds the programs of the person before those of the computer.
fn puts_home_programs_first(kit: &Kit) {
    let shell = kit.path("bin/login-shell");
    let script = std::fs::read_to_string(&shell).unwrap();
    std::fs::write(
        &shell,
        script.replacen(
            "export LOGIN_ONLY",
            "PATH=$HOME/bin:$PATH\nexport PATH\nexport LOGIN_ONLY",
            1,
        ),
    )
    .unwrap();
}

async fn fixture_from(setup: Setup, continued: Continued) -> Fixture {
    let Setup {
        grant,
        replies,
        poll_gate,
        renewal,
    } = setup;
    let kit = Kit::unstarted(continued.claude);
    let home = Home::at(kit.path("daemon"));
    home.ensure().unwrap();
    let folder = kit.path("work").canonicalize().unwrap();
    continued.prepare(&kit.path(""), &home, &folder);
    puts_home_programs_first(&kit);
    prepare_local_policy(&home, &folder);
    let mut authority = protected::Protected::new(&kit.path(""), home.dir());
    std::fs::write(
        folder.join("supervisor-descriptor"),
        format!("{}\n", authority.inherited_descriptor_path().display()),
    )
    .unwrap();
    let hub = Hub(
        Arc::new(Mutex::new(Launch {
            folder: folder.clone(),
            claims: Vec::new(),
            claim: if poll_gate.is_some() {
                Claim::Taken
            } else {
                Claim::Available
            },
            runner: None,
            summary: false,
            summary_attempts: 0,
            done: false,
            delivered: 0,
            receipts: 0,
            withdrawn: false,
            refusal: None,
            lost_refusal: None,
            poll_gate,
            offer: None,
            stop: super::whole_tree::Stop::default(),
            continued: continued.parameters,
        })),
        grant,
        replies,
        renewal,
    );
    let serving = authority.serve(routes(hub.clone()));
    authority.enrol().await;
    authority.start().await;
    (RemoteKit { authority, kit }, home, folder, hub, serving)
}

fn routes(hub: Hub) -> Router {
    k8::routes(publication::routes(Router::new()))
        .route("/work/v1/claim", post(super::claim))
        .route("/work/v1/report", post(report_work))
        .route("/work/v1/thread-dispatch", post(dispatch))
        .route("/work/v1/thread-launch-evidence", post(evidence))
        .route("/work/v1/commands", post(commands::poll))
        .route("/work/v1/command-result", post(commands::receipt))
        .route("/work/v1/thread-control", post(super::whole_tree::control))
        .with_state(hub)
}

/// A session file of Claude Code in `folder`, as one that Anima did not start (K8 Section 13.1).
fn list_session(person: &std::path::Path, folder: &std::path::Path, session: &str) {
    let project = person.join(".claude/projects/-work");
    std::fs::create_dir_all(&project).unwrap();
    let line = json!({
        "type": "user", "timestamp": "2026-12-08T09:00:00Z", "cwd": folder,
        "message": { "content": "An earlier prompt" },
    });
    std::fs::write(
        project.join(format!("{session}.jsonl")),
        format!("{line}\n"),
    )
    .unwrap();
}

fn prepare_local_policy(home: &Home, folder: &std::path::Path) {
    let settings = json!({
        "threads": true, "ceiling": "ask", "allowedFolders": [folder],
        "targets": [{ "project": PROJECT, "folder": folder, "program": "claude_code" }],
    });
    private_file::write(
        home.dir(),
        "remote-code-settings.json",
        &serde_json::to_vec(&settings).unwrap(),
    )
    .unwrap();
    private_file::write(
        home.dir(),
        "thread-sync.json",
        br#"{"shareTranscripts":true}"#,
    )
    .unwrap();
}
