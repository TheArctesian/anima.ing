//! A runner with its folders in a temporary folder, a survey that the test sets, and the hub end
//! of its channel. The helpers are the real program, as the user of the test: a container test
//! (need-human-testing.md) checks the change of user.

use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use anima_runner::{
    children::Children,
    install::{self, Installer, Recipe},
    privilege::Identity,
    supervisor::{
        self, Close, Context, Drive, Life, Logins, Runs, Surroundings, Vendor, login::LIMIT,
        session::Queues,
    },
};
use anima_runner_channel::{
    admission::Need,
    frame,
    message::{Egress, Limits, Version, decode_from_runner, from_runner::FromRunner},
};
use rustix::thread::{
    CapabilitySet, CapabilitySets, capabilities, clear_ambient_capability_set, set_capabilities,
};
use serde_json::{Value, json};
use tokio::{
    io::DuplexStream,
    sync::{mpsc, watch},
    task::JoinHandle,
    time::timeout,
};

pub const RESTRICTED: Surroundings = Surroundings {
    egress: Egress::Restricted,
    limits: Some(Limits {
        memory_mib: 8192,
        processors: 2.0,
        host_memory_mib: 16_384,
        host_processors: 4,
        free_disk_mib: 10_000,
    }),
};

/// How often a run's login file is read in the tests.
pub const REFRESH_EVERY: Duration = Duration::from_millis(100);

pub const RUN: &str = "0190a000-0000-7000-8000-0000000000a1";
/// The account of the hub whose sign-in a run holds.
pub const ACCOUNT: &str = "0190a000-0000-7000-8000-00000000acc0";
pub const SIGN_IN: &[u8] = b"{\"tokens\":\"zq-sign-in-marker\"}";

/// The start of a run with no repository.
pub fn start(run: &str) -> Value {
    use base64::Engine as _;
    json!({
        "type": "start", "run": run, "program": "codex", "kind": "bot_run", "access": "full",
        "prompt": "zq-prompt-marker", "signIn": {"account": ACCOUNT, "copy": 7, "form": "login_file", "bytes": base64::engine::general_purpose::STANDARD.encode(SIGN_IN)},
        "limits": {"seconds": 14400}
    })
}

/// The supervisor clears its inheritable and ambient sets at its start; the test thread does too,
/// so that the check of each child holds on a host whose session passes a set down.
pub fn clear_inheritable() {
    let now = capabilities(None).expect("the sets");
    set_capabilities(
        None,
        CapabilitySets {
            inheritable: CapabilitySet::empty(),
            ..now
        },
    )
    .expect("cleared");
    clear_ambient_capability_set().expect("cleared");
}

pub struct Runner {
    pub folder: tempfile::TempDir,
    pub hub: DuplexStream,
    pub served: JoinHandle<Close>,
    pub stop: watch::Sender<bool>,
}

impl Runner {
    pub fn runs(&self) -> PathBuf {
        self.folder.path().join("runs")
    }

    pub fn work(&self) -> PathBuf {
        self.folder.path().join("work")
    }

    pub async fn send(&mut self, value: &Value) {
        frame::write(&mut self.hub, &serde_json::to_vec(value).expect("json"))
            .await
            .expect("sent");
    }

    pub async fn next(&mut self) -> FromRunner {
        let bytes = timeout(Duration::from_secs(10), frame::read(&mut self.hub))
            .await
            .expect("in time")
            .expect("a frame")
            .expect("open");
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            !text.contains("zq-sign-in-marker") && !text.contains("zq-prompt-marker"),
            "LOG-007: no secret in a frame"
        );
        decode_from_runner(&bytes).expect("a frame of the runner")
    }

    /// The next frame that is not a ping.
    pub async fn next_frame(&mut self) -> FromRunner {
        loop {
            match self.next().await {
                FromRunner::Ping => {}
                frame => return frame,
            }
        }
    }
}

/// A runner with two slots that serves one channel with `drive`.
pub fn runner(drive: Arc<dyn Drive>, surroundings: Surroundings) -> Runner {
    runner_with(|_| drive, surroundings)
}

/// What a drive of a test may share with the runner.
pub struct Parts<'runner> {
    pub children: &'runner Children,
    pub programs: PathBuf,
    pub record: &'runner Arc<Mutex<Runs>>,
    pub outbound: &'runner mpsc::Sender<FromRunner>,
}

/// The drive of the runner with `catalogue`, as `main` makes it.
pub fn vendor(catalogue: &'static [Recipe]) -> impl FnOnce(Parts<'_>) -> Arc<dyn Drive> {
    move |parts| {
        Arc::new(Vendor {
            children: parts.children.clone(),
            programs: parts.programs,
            catalogue,
            record: Arc::clone(parts.record),
            outbound: parts.outbound.clone(),
        })
    }
}

/// A runner with two slots that serves one channel with the drive that `drive` makes.
pub fn runner_with(
    drive: impl FnOnce(Parts<'_>) -> Arc<dyn Drive>,
    surroundings: Surroundings,
) -> Runner {
    serving(drive, surroundings, |_| (install::CATALOGUE, LIMIT))
}

/// The context of a channel: `life`, the installs and the sign-ins of the hub beside it.
fn context(
    life: Life,
    (catalogue, limit): (&'static [Recipe], Duration),
    surroundings: Surroundings,
) -> Context {
    let folder = life
        .runs_folder
        .parent()
        .expect("the folder of the test")
        .to_path_buf();
    let installer = Arc::new(Installer {
        children: life.children.clone(),
        user: Identity(life.first_run),
        programs: folder.join("programs"),
        http: reqwest::Client::new(),
        one: tokio::sync::Mutex::default(),
        catalogue,
        proc: life.proc.clone(),
    });
    let mut logins = Logins::new(
        Arc::clone(&installer),
        Identity(life.first_run),
        life.runs_folder.clone(),
        life.outbound.clone(),
    );
    logins.limit = limit;
    let outbound = life.outbound.clone();
    Context {
        life: Arc::new(life),
        survey: Arc::new(supervisor::Fixed(surroundings)),
        installs: supervisor::installing(&installer, outbound),
        installer,
        logins: Arc::new(logins),
        version: Version::new("0.9.3").expect("a version"),
        data: folder,
    }
}

/// As [`runner_with`], with the catalogue of the install that `catalogue` makes in `programs/`, and
/// the longest sign-in of the hub.
pub fn serving(
    drive: impl FnOnce(Parts<'_>) -> Arc<dyn Drive>,
    surroundings: Surroundings,
    catalogue: impl FnOnce(&Path) -> (&'static [Recipe], Duration),
) -> Runner {
    let folder = tempfile::tempdir().expect("a folder");
    for name in ["runs", "work", "proc", "programs"] {
        std::fs::create_dir(folder.path().join(name)).expect("a folder");
    }
    let (catalogue, limit) = catalogue(&folder.path().join("programs"));
    let me = rustix::process::getuid().as_raw();
    let children = Children {
        program: PathBuf::from(env!("CARGO_BIN_EXE_anima-runner")),
        switch: false,
    };
    let (outbound, mut reports) = mpsc::channel(supervisor::session::QUEUE);
    let record = Arc::new(Mutex::new(Runs::new(2, Need::PLACEHOLDER)));
    let drive = drive(Parts {
        children: &children,
        programs: folder.path().join("programs"),
        record: &record,
        outbound: &outbound,
    });
    let life = Life {
        children: children.clone(),
        runs_folder: folder.path().join("runs"),
        work_folder: folder.path().join("work"),
        // An empty `/proc`: the user of each slot is the user of the test, whose processes stay.
        proc: folder.path().join("proc"),
        first_run: me,
        drive,
        record,
        outbound: outbound.clone(),
        refresh_every: REFRESH_EVERY,
    };
    let context = context(life, (catalogue, limit), surroundings);
    let (hub, runner) = tokio::io::duplex(2 * 1024 * 1024);
    let (stop, mut stopped) = watch::channel(false);
    let served = tokio::spawn(async move {
        let queues = Queues {
            outbound: &mut reports,
            shutdown: &mut stopped,
        };
        supervisor::session::serve(runner, &context, queues).await
    });
    Runner {
        folder,
        hub,
        served,
        stop,
    }
}
