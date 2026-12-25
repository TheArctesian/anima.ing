//! The models of voice control in the running daemon (`contracts/compute/voice-models.md`): loaded with no hub, and
//! stopped by what a person, the files or the hub say.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anima_daemon::config::home::{HOME_VARIABLE, Home};
use anima_daemon::model::cycle::Node;
use anima_daemon::model::install::place_archive;
use anima_daemon::model::voice::policy::{Asked, Source};
use anima_daemon::model::voice::{keep, switch};
use anima_daemon::runtime::model_work::node;
use anima_daemon::work_switch;
use daemon_core::model_work::order::Parameters;
use daemon_core::model_work::voice::standing::Standing;
use daemon_core::model_work::voice::switch::{Agreed, AgreedFile, Switch};
use daemon_core::wire::WorkType;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use uuid::Uuid;

use super::kit::{FAKE_RUNTIME, PROGRAM, archive, contained, entry, release, target};
use super::servers::order;

mod speech;
mod trial;

const DEVICE: Uuid = Uuid::from_u128(0x0192_f6aa_0000_7000_8000_0000_0000_0051);
const COPY: Uuid = Uuid::from_u128(0x0192_f6aa_0000_7000_8000_0000_0000_0052);
const OTHER: Uuid = Uuid::from_u128(0x0192_f6aa_0000_7000_8000_0000_0000_0053);
const MODEL: &[u8] = b"GGUF";
const EVERY: Duration = Duration::from_millis(500);
const SOURCES_FILE: &str = "model-sources.json";
const POLICY: &str = r#"{"version":2,"permitted":true,"memoryShare":100,"quietHours":null}"#;

struct Machine {
    _root: tempfile::TempDir,
    home: Home,
    first_port: u16,
}

impl Machine {
    /// A daemon folder with an installed runtime, a copy and the switch that a person turned on.
    fn new(first_port: u16) -> Self {
        let root = tempfile::tempdir().expect("a folder");
        let home = Home::at(root.path().join("daemon"));
        home.ensure().expect("the daemon folder");
        let machine = Self {
            _root: root,
            home,
            first_port,
        };
        let folders = machine.node().folders;
        place_archive(
            archive(&[(PROGRAM, 0o755, Some(FAKE_RUNTIME.as_bytes()))]),
            &target(&folders, 0),
        )
        .expect("installed");
        std::fs::write(folders.release(&release()).join("bin/mode"), "serve").expect("the mode");
        for copy in [COPY, OTHER] {
            std::fs::create_dir_all(machine.folder(copy)).expect("a copy");
            std::fs::write(machine.folder(copy).join("model.gguf"), MODEL).expect("a model");
        }
        machine.turn_on(COPY);
        machine
    }

    fn folder(&self, copy: Uuid) -> PathBuf {
        self.home.dir().join("models/copies").join(copy.to_string())
    }

    fn turn_on(&self, copy: Uuid) {
        let sha256 = anima_daemon::model::fetch::hex(&Sha256::digest(MODEL));
        let choice = Agreed {
            copy,
            files: vec![AgreedFile {
                name: "model.gguf".to_owned(),
                size_bytes: 4,
                sha256,
            }],
        };
        switch::write(self.home.dir(), &Switch::on(None, Some(choice))).expect("on");
    }

    fn node(&self) -> Node {
        let env = |name: &str| match name {
            HOME_VARIABLE => Some(self.home.dir().to_string_lossy().into_owned()),
            name => std::env::var(name).ok(),
        };
        let mut node = node(&self.home, DEVICE, env).expect("a node");
        if !self.home.dir().join(SOURCES_FILE).exists() {
            node.sources.sources = vec![entry(), speech::entry()];
        }
        node.launcher = PathBuf::from(env!("CARGO_BIN_EXE_anima-daemon"));
        node.ports = self.first_port..=self.first_port + 9;
        node
    }

    /// Voice control as the daemon runs it, with `asked` in place of the hub.
    fn start(&self, asked: Asked) -> Running {
        let node = self.node();
        let (halt, halted) = watch::channel(false);
        let source = Source {
            origin: "https://hub.example".to_owned(),
            ask: Box::new(move || {
                let asked = asked.clone();
                Box::pin(async move { asked })
            }),
        };
        let kept = tokio::spawn(keep(
            node.clone(),
            source,
            self.home.clone(),
            (EVERY, halted),
        ));
        Running { node, halt, kept }
    }

    fn choice(&self) -> Value {
        self.published("choice")
    }

    fn published(&self, job: &str) -> Value {
        let path = self.home.dir().join("model-address/voice.json");
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .map_or(Value::Null, |published| published[job].clone())
    }

    /// The choice once its state is `state`, or the last one after `seconds`.
    async fn reaches(&self, state: &str, seconds: u32) -> Value {
        self.job_reaches("choice", state, seconds).await
    }

    async fn job_reaches(&self, job: &str, state: &str, seconds: u32) -> Value {
        for _ in 0..seconds * 10 {
            if self.published(job)["state"] == state {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        self.published(job)
    }

    /// One run with a hub that gives the limits, so that the daemon keeps them.
    async fn learns_the_policy(&self) {
        let running = self.start(limits());
        let choice = self.reaches("ready", 10).await;
        running.end().await;
        assert_eq!(choice["state"], "ready", "{choice}");
    }
}

struct Running {
    node: Node,
    halt: watch::Sender<bool>,
    kept: JoinHandle<()>,
}

impl Running {
    async fn end(self) {
        let _ = self.halt.send(true);
        self.kept.await.expect("voice control ends");
        self.node.servers.lock().await.stop_all().await;
    }
}

fn limits() -> Asked {
    Asked::Limits(Standing::read(POLICY.as_bytes()).expect("the limits"))
}

fn stopped(reason: &str) -> Value {
    json!({ "state": "stopped", "reason": reason, "server": null })
}

fn preset(home: &Path) -> String {
    let path = home.join(format!("model-state/servers/{DEVICE}/preset.ini"));
    std::fs::read_to_string(path).expect("the preset")
}

#[tokio::test]
async fn voc_044_a_voice_model_loads_with_no_hub_until_the_person_stops_work() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::new(41_900);
    machine.learns_the_policy().await;

    let work = machine.start(Asked::Silent);
    let ready = machine.reaches("ready", 10).await;
    let preset = preset(machine.home.dir());
    work_switch::set(machine.home.dir(), false).expect("off");
    let off = machine.reaches("stopped", 20).await;
    work.end().await;

    assert_eq!(ready["state"], "ready", "{ready}");
    let server = &ready["server"];
    assert_eq!(server["copy"], json!(COPY));
    assert_eq!(server["runtime"], "llama_server");
    assert!((41_900..=41_909).contains(&server["port"].as_u64().expect("a port")));
    assert!(server["key"].as_str().is_some_and(|key| key.len() == 44));
    assert!(preset.contains("cache-ram = 0"), "{preset}");
    assert_eq!(off, stopped("switch_off"));
}

#[tokio::test]
async fn voc_045_a_machine_that_no_hub_ever_answered_loads_nothing() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::new(41_910);
    let work = machine.start(Asked::Silent);
    let choice = machine.reaches("stopped", 15).await;
    work.end().await;
    assert_eq!(choice, stopped("policy_unknown"));
}

#[tokio::test]
async fn voc_045_the_end_of_the_enrolment_ends_the_kept_policy() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::new(41_920);
    machine.learns_the_policy().await;
    let work = machine.start(Asked::Ended);
    let choice = machine.reaches("stopped", 25).await;
    work.end().await;
    assert_eq!(choice, stopped("policy_unknown"));
}

#[tokio::test]
async fn voc_022_a_changed_file_waits_for_the_person_also_after_a_restart() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::new(41_930);
    machine.learns_the_policy().await;
    let model = machine.folder(COPY).join("model.gguf");
    std::fs::write(&model, b"GGUX").expect("a different file");
    let work = machine.start(Asked::Silent);
    let changed = machine.reaches("stopped", 10).await;
    work.end().await;
    std::fs::write(&model, MODEL).expect("the first file");
    let work = machine.start(Asked::Silent);
    let still = machine.reaches("stopped", 10).await;
    work.end().await;
    machine.turn_on(COPY);
    let work = machine.start(Asked::Silent);
    let again = machine.reaches("ready", 10).await;
    work.end().await;

    assert_eq!(changed, stopped("copy_changed"));
    assert_eq!(still, stopped("copy_changed"));
    assert_eq!(again["state"], "ready", "{again}");
}

#[tokio::test]
async fn voc_045_an_unload_of_the_hub_holds_until_the_person_turns_voice_on_again() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::new(41_940);
    let work = machine.start(limits());
    let ready = machine.reaches("ready", 10).await;
    let unload = Parameters::Unload {
        server: DEVICE,
        copy: COPY,
    };
    let ordered = work
        .node
        .clone()
        .run(&order(WorkType::ModelUnload, unload))
        .await;
    let unloaded = machine.reaches("stopped", 30).await;
    work.end().await;
    let work = machine.start(Asked::Silent);
    let restarted = machine.reaches("stopped", 10).await;
    work.end().await;

    assert_eq!(ready["state"], "ready", "{ready}");
    assert_eq!(ordered, Ok(None));
    assert_eq!(unloaded, stopped("stopped_by_hub"));
    assert_eq!(restarted, stopped("stopped_by_hub"));
}

#[tokio::test]
async fn voc_022_a_different_copy_of_the_person_takes_the_place_of_the_first() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::new(41_950);
    machine.learns_the_policy().await;
    let work = machine.start(Asked::Silent);
    let first = machine.reaches("ready", 10).await;
    machine.turn_on(OTHER);
    let mut second = machine.choice();
    for _ in 0..300 {
        if second["server"]["copy"] == json!(OTHER) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        second = machine.choice();
    }
    let preset = preset(machine.home.dir());
    work.end().await;

    assert_eq!(first["server"]["copy"], json!(COPY));
    assert_eq!(second["server"]["copy"], json!(OTHER), "{second}");
    assert!(!preset.contains(&COPY.to_string()), "{preset}");
}

#[test]
fn voc_022_only_a_person_in_a_terminal_turns_voice_on() {
    let root = tempfile::tempdir().expect("a folder");
    let run = |words: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_anima-daemon"))
            .arg("voice-models")
            .args(words)
            .env(HOME_VARIABLE, root.path().join("daemon"))
            .stdin(std::process::Stdio::null())
            .output()
            .expect("the program runs")
    };
    let copy = COPY.to_string();
    let on = run(&["on", "--choice", &copy]);
    let written = root.path().join("daemon/voice-models").exists();
    let off = run(&["off"]);
    let shown = run(&["show", "--json"]);
    let words = run(&["on"]);

    assert!(!on.status.success(), "no terminal");
    assert!(String::from_utf8_lossy(&on.stderr).contains("a person"));
    assert!(!written, "a refusal writes nothing");
    assert!(off.status.success(), "{off:?}");
    let shown: Value = serde_json::from_slice(&shown.stdout).expect("json");
    assert_eq!(shown["on"], json!(false));
    assert_eq!(shown["choice"]["state"], "off");
    assert!(!words.status.success(), "on needs a model");
}
