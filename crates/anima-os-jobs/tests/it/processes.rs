//! The lock between two programs, and a program that is killed.
use crate::{Machine, NOW, name};
use anima_os_jobs::{AfterRestart, Error, Folders, Journal, Row, State};
use std::{
    fs::File,
    io::{BufRead as _, BufReader},
    process::{Child, Command, Stdio},
    time::Duration,
};
use uuid::Uuid;

const ROOT: &str = "ANIMA_JOBS_TEST_ROOT";
const JOB: &str = "ANIMA_JOBS_TEST_JOB";

/// Not a test of its own: the other program, which starts the job and never finishes.
#[test]
#[ignore = "runs only as the other program"]
fn other_program() {
    let root = std::path::PathBuf::from(std::env::var_os(ROOT).expect("root"));
    let id: Uuid = std::env::var(JOB).expect("job").parse().expect("id");
    let folders = Folders {
        records: root.join("persist"),
        volatile: root.join("run"),
    };
    let journal = Journal::open(&folders, name("drives")).expect("open");
    let _worker = journal.start(id, NOW).expect("start");
    println!("\nstarted");
    std::thread::sleep(Duration::from_secs(60));
}

fn other(machine: &Machine, id: Uuid) -> Child {
    let root = machine.folders.records.parent().expect("root");
    let mut child = Command::new(std::env::current_exe().expect("this program"))
        .args([
            "--exact",
            "processes::other_program",
            "--ignored",
            "--nocapture",
        ])
        .env(ROOT, root)
        .env(JOB, id.to_string())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn");
    let output = BufReader::new(child.stdout.take().expect("output"));
    let started = output
        .lines()
        .map_while(Result::ok)
        .any(|line| line == "started");
    assert!(started, "the other program did not start the job");
    child
}

fn state(machine: &Machine) -> State {
    match &machine.rows()[0] {
        Row::Job(job) => job.record.state,
        Row::Unreadable(row) => panic!("{row:?}"),
    }
}

#[test]
fn a_killed_program_leaves_interrupted_work() {
    let machine = Machine::new();
    let id = machine.queued(AfterRestart::Resume);
    let mut child = other(&machine, id);
    let started = machine.journal.start(id, NOW);
    let while_running = state(&machine);
    let recovered = machine.journal.recover(NOW).expect("recover").len();
    child.kill().expect("kill");
    child.wait().expect("wait");

    assert!(matches!(started, Err(Error::Busy)));
    assert_eq!(while_running, State::Running);
    assert_eq!(recovered, 0, "running work is left alone");
    assert_eq!(state(&machine), State::Interrupted);
    assert_eq!(machine.journal.recover(NOW).expect("recover").len(), 1);
    machine.journal.start(id, NOW).expect("resume");
}

#[test]
fn a_slow_program_with_the_journal_does_not_lose_the_result() {
    let machine = Machine::new();
    let (id, worker) = machine.running(AfterRestart::Resume);
    let lock = File::open(machine.folders.records.join("drives/lock")).expect("lock file");
    lock.lock().expect("lock");
    std::thread::scope(|scope| {
        let end = scope.spawn(|| worker.succeed(NOW));
        // Longer than the five seconds after which other changes give up.
        std::thread::sleep(Duration::from_secs(6));
        lock.unlock().expect("unlock");
        end.join().expect("thread").expect("succeed");
    });
    assert_eq!(machine.state(id), State::Succeeded);
}
