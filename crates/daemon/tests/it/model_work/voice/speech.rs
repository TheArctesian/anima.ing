//! The speech copy in the running daemon: a server of its own, which only `voice.json` names.

#[cfg(not(target_os = "linux"))]
use anima_daemon::model::tree::Identity;
use anima_daemon::model::voice::agree;
use anima_daemon::model::voice::command::{self, Turn, VoiceError};
use daemon_core::model_work::names::{Backend, Runtime};
use daemon_core::model_work::releases::{Release, SourceEntry};

use super::*;
use crate::model_work::kit::entry as llama_entry;

const SPEECH: Uuid = Uuid::from_u128(0x0192_f6aa_0000_7000_8000_0000_0000_0054);
const PROGRAM: &str = "bin/anima-speech";
const FILES: [&str; 4] = [
    "decoder.int8.onnx",
    "encoder.int8.onnx",
    "joiner.int8.onnx",
    "tokens.txt",
];

/// Answers each recording with the words of the file `words`, and only to its own key.
const FAKE_SPEECH: &str = r#"#!/usr/bin/perl
use strict;
use IO::Socket::INET;
use File::Basename;
my ($port, $model) = @ARGV[1, 3];
-f "$model/tokens.txt" or exit 3;
exit 4 if -e dirname($0) . "/broken";
open(my $w, '<', dirname($0) . "/words"); my $words = <$w>; close($w); chomp $words;
my $s = IO::Socket::INET->new(LocalAddr => '127.0.0.1', LocalPort => $port, Listen => 5, ReuseAddr => 1) or exit 2;
while (my $c = $s->accept()) {
    my ($line, $length, $known) = (scalar(<$c>) // "", 0, 0);
    while (my $h = <$c>) {
        last if $h eq "\r\n";
        $length = $1 if $h =~ /^content-length: (\d+)/i;
        $known = 1 if $h =~ /^authorization: Bearer (\S+)/i && $1 eq $ENV{ANIMA_SPEECH_KEY};
    }
    read($c, my $request, $length);
    my $right = $known && $length > 0 && $line =~ m{^POST /anima/v1/speech };
    my $body = $right ? "{\"text\":\"$words\"}" : '{"error":{"code":"key_wrong"}}';
    print $c "HTTP/1.1 " . ($right ? "200 OK" : "401 No") . "\r\nConnection: close\r\nContent-Length: " . length($body) . "\r\n\r\n" . $body;
    close($c);
}
"#;

fn release() -> Release {
    Release {
        runtime: Runtime::AnimaSpeech,
        version: "v1".to_owned(),
        backend: Backend::Cpu,
    }
}

pub fn entry() -> SourceEntry {
    SourceEntry {
        runtime: "anima_speech".to_owned(),
        version: "v1".to_owned(),
        program: PROGRAM.to_owned(),
        ..llama_entry()
    }
}

/// The file of a machine that names its own sources (K11 Section 6).
pub const SOURCES_FILE: &str = "model-sources.json";

/// The fake releases, unless the machine names its own.
pub fn name_fakes(home: &Home, node: &mut Node) {
    if !home.dir().join(SOURCES_FILE).exists() {
        node.sources.sources = vec![llama_entry(), entry()];
    }
}

impl Machine {
    /// Installs a speech server that hears `words`, and turns on only the speech copy.
    fn hears(first_port: u16, words: &str) -> Self {
        let machine = Self::new(first_port);
        let folders = machine.node().folders;
        let target = anima_daemon::model::install::Target {
            release: release(),
            entry: entry(),
            ..target(&folders, 0)
        };
        let program = archive(&[(PROGRAM, 0o755, Some(FAKE_SPEECH.as_bytes()))]);
        place_archive(program, &target).expect("installed");
        machine.words(words);
        std::fs::create_dir_all(machine.folder(SPEECH)).expect("a copy");
        for name in FILES {
            std::fs::write(machine.folder(SPEECH).join(name), b"model").expect("a file");
        }
        machine.turn_on_speech(None);
        machine
    }

    fn words(&self, words: &str) {
        let folder = self.node().folders.release(&release());
        std::fs::write(folder.join("bin/words"), words).expect("the words");
    }

    fn turn_on_speech(&self, choice: Option<Agreed>) {
        let speech = agree(&self.node().folders.models, SPEECH).expect("the files");
        switch::write(self.home.dir(), &Switch::on(Some(speech), choice)).expect("on");
    }

    async fn speech_reaches(&self, state: &str) -> Value {
        self.job_reaches("speech", state, 20).await
    }
}

const RIGHT: &str = "we are on our way HOME";

#[tokio::test]
async fn voc_044_speech_has_a_server_of_its_own_that_chat_never_reads() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::hears(41_970, RIGHT);
    let choice = agree(&machine.node().folders.models, COPY).expect("the files");
    machine.turn_on_speech(Some(choice));
    let work = machine.start(limits());
    let speech = machine.speech_reaches("ready").await;
    let choice = machine.reaches("ready", 10).await;
    let list = std::fs::read(machine.home.dir().join("model-address/servers.json"));
    let list: Value = serde_json::from_slice(&list.expect("the list")).expect("json");
    let usable = anima_daemon::model::load::usable(1.0);
    let (models, _) = work.node.loads.report(&usable).await.expect("a report");
    machine.turn_on(COPY);
    let off = machine.speech_reaches("off").await;
    let still = machine.choice();
    let left = work.node.servers.lock().await.map.contains_key(&SPEECH);
    work.end().await;

    assert_eq!(speech["state"], "ready", "{speech}");
    assert_eq!(speech["server"]["copy"], json!(SPEECH));
    assert_eq!(speech["server"]["runtime"], "anima_speech");
    assert_ne!(speech["server"]["key"], choice["server"]["key"]);
    let runtimes = list["servers"].as_array().expect("servers").iter();
    let runtimes: Vec<_> = runtimes.map(|server| &server["runtime"]).collect();
    assert_eq!(runtimes, [&json!("llama_server")], "{list}");
    let held = &models[&SPEECH][0];
    assert_eq!(held["reservedBytes"], 40, "two bytes for each of the files");
    assert_eq!(held["pinned"], json!(true));
    assert_eq!(off["server"], Value::Null, "{off}");
    assert_eq!(still["state"], "ready", "the choice goes on: {still}");
    assert!(!left, "the speech server is gone");
}

#[tokio::test]
async fn cmp_006_a_speech_server_that_hears_other_words_waits_for_the_person() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::hears(41_980, "we are on our way");
    let work = machine.start(limits());
    let failed = machine.speech_reaches("stopped").await;
    work.end().await;
    machine.words(RIGHT);
    let work = machine.start(Asked::Silent);
    let still = machine.speech_reaches("stopped").await;
    machine.turn_on_speech(None);
    let again = machine.speech_reaches("ready").await;
    work.end().await;

    assert_eq!(failed, stopped("probe_failed"));
    assert_eq!(still, stopped("probe_failed"));
    assert_eq!(again["state"], "ready", "{again}");
}

#[tokio::test]
async fn voc_045_an_unload_of_the_speech_copy_by_the_hub_stops_its_server() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::hears(41_990, RIGHT);
    let work = machine.start(limits());
    let ready = machine.speech_reaches("ready").await;
    let unload = Parameters::Unload {
        server: SPEECH,
        copy: SPEECH,
    };
    let ordered = work
        .node
        .clone()
        .run(&order(WorkType::ModelUnload, unload))
        .await;
    let unloaded = machine.speech_reaches("stopped").await;
    let left = work.node.servers.lock().await.map.contains_key(&SPEECH);
    work.end().await;

    assert_eq!(ready["state"], "ready", "{ready}");
    assert_eq!(ordered, Ok(None));
    assert_eq!(unloaded, stopped("stopped_by_hub"));
    assert!(!left, "no server stays");
}

#[tokio::test]
async fn voc_022_a_speech_server_that_ended_is_checked_again_before_it_serves() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::hears(41_890, RIGHT);
    let work = machine.start(limits());
    let first = machine.speech_reaches("ready").await;
    let tokens = machine.folder(SPEECH).join("tokens.txt");
    std::fs::write(tokens, b"other").expect("a changed file");
    // The daemon looks at its servers each 15 seconds; here the test does it, after the end of the process.
    {
        let mut servers = work.node.servers.lock().await;
        let server = servers.map.get_mut(&SPEECH).expect("the speech server");
        let (running, _) = server.running.as_mut().expect("a process");
        running.child.kill().await.expect("ended");
        servers.cycle(0, |_| PathBuf::from("/nonexistent")).await;
    }
    let changed = machine.speech_reaches("stopped").await;
    work.end().await;

    assert_eq!(first["state"], "ready", "{first}");
    assert_eq!(changed, stopped("copy_changed"));
}

#[tokio::test]
async fn voc_045_a_person_who_asks_again_gets_a_failed_model_before_the_wait_ends() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::hears(41_870, RIGHT);
    let broken = machine
        .node()
        .folders
        .release(&release())
        .join("bin/broken");
    std::fs::write(&broken, "").expect("a broken server");
    let work = machine.start(limits());
    let failed = machine.speech_reaches("stopped").await;
    std::fs::remove_file(&broken).expect("a good server");
    tokio::time::sleep(EVERY * 4).await;
    let waits = machine.published("speech");
    let again = Turn::Again { application: true };
    let agent = |name: &str| (name == "CLAUDECODE").then(|| "1".to_owned());
    let refused = command::run(&machine.home, &again, agent);
    tokio::time::sleep(EVERY * 4).await;
    let still = machine.published("speech");
    command::run(&machine.home, &again, |_| None).expect("asked");
    let ready = machine.speech_reaches("ready").await;
    work.end().await;

    assert_eq!(failed, stopped("load_failed"));
    assert_eq!(waits, stopped("load_failed"));
    assert!(matches!(refused, Err(VoiceError::NotAPerson)));
    assert_eq!(still, stopped("load_failed"));
    assert_eq!(ready["state"], "ready", "{ready}");
}

/// What the daemon needs to read the tree of a server.
#[cfg(target_os = "linux")]
type Roots = Option<PathBuf>;
#[cfg(not(target_os = "linux"))]
type Roots = (Identity, Vec<Identity>);

/// One look at the servers while the tree of the speech server does not read, as on a computer that is too busy; with
/// `whole`, while it reads again. Gives what was there before.
async fn unread(work: &Running, whole: Option<Roots>) -> Roots {
    let mut servers = work.node.servers.lock().await;
    let server = servers.map.get_mut(&SPEECH).expect("the speech server");
    let (running, _) = server.running.as_mut().expect("a process");
    #[cfg(target_os = "linux")]
    let before = std::mem::replace(&mut running.cgroup, whole.flatten());
    #[cfg(not(target_os = "linux"))]
    let before = {
        let nobody = Identity {
            start: "never".to_owned(),
            ..running.leader.clone()
        };
        let (leader, known) = whole.unwrap_or_else(|| (nobody, Vec::new()));
        (
            std::mem::replace(&mut running.leader, leader),
            std::mem::replace(&mut running.known, known),
        )
    };
    servers.cycle(0, |_| PathBuf::from("/nonexistent")).await;
    before
}

#[tokio::test]
async fn rtc_006_a_speech_server_whose_sockets_do_not_read_once_goes_on() {
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::hears(41_860, RIGHT);
    let work = machine.start(limits());
    let first = machine.speech_reaches("ready").await;
    let whole = unread(&work, None).await;
    let kept_back = machine.published("speech");
    unread(&work, Some(whole)).await;
    let again = machine.speech_reaches("ready").await;
    work.end().await;

    assert_eq!(first["state"], "ready", "{first}");
    assert_eq!(kept_back["server"], Value::Null, "nobody gets its address");
    assert_eq!(again["server"], first["server"], "the same process and key");
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn rtc_006_a_speech_server_that_left_its_tree_ends_at_once() {
    use anima_daemon::model::supervise::ServerState;
    use daemon_core::model_work::cause::Cause;
    let Some(_isolation) = contained() else {
        return;
    };
    let machine = Machine::hears(41_850, RIGHT);
    let work = machine.start(limits());
    let first = machine.speech_reaches("ready").await;
    let state = {
        let mut servers = work.node.servers.lock().await;
        let server = servers.map.get_mut(&SPEECH).expect("the speech server");
        let (running, _) = server.running.as_mut().expect("a process");
        running.leader.start = "never".to_owned();
        servers.cycle(0, |_| PathBuf::from("/nonexistent")).await;
        servers.map[&SPEECH].state
    };
    work.end().await;

    assert_eq!(first["state"], "ready", "{first}");
    assert_eq!(state, ServerState::Failed(Cause::Listener));
}
