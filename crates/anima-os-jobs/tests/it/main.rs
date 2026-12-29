//! The job journal and its reader on real folders, with real locks and processes.
#![cfg(unix)]
mod journal;
mod processes;
mod reader;
mod retry;

use anima_os_jobs::{
    AfterRestart, Draft, Folders, Journal, Name, Progress, Recovery, Row, Source, State, Unit,
    Worker, read,
};
use std::path::PathBuf;
use tempfile::TempDir;
use uuid::Uuid;

const NOW: u64 = 1_800_000_000;

struct Machine {
    folders: Folders,
    journal: Journal,
    _root: TempDir,
}

impl Machine {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("folder");
        let folders = Folders {
            records: root.path().join("persist"),
            volatile: root.path().join("run"),
        };
        std::fs::create_dir(&folders.records).expect("records");
        std::fs::create_dir(&folders.volatile).expect("volatile");
        Self {
            journal: Journal::open(&folders, name("drives")).expect("journal"),
            folders,
            _root: root,
        }
    }

    fn queued(&self, after_restart: AfterRestart) -> Uuid {
        let id = Uuid::now_v7();
        self.journal
            .create(draft(id, "replace", after_restart), NOW)
            .expect("create");
        id
    }

    fn running(&self, after_restart: AfterRestart) -> (Uuid, Worker) {
        let id = self.queued(after_restart);
        (id, self.start(id))
    }

    fn start(&self, id: Uuid) -> Worker {
        self.journal.start(id, NOW).expect("start")
    }

    /// Why the job cannot start.
    fn refusal(&self, id: Uuid) -> String {
        let refused = self.journal.start(id, NOW).expect_err("refused");
        refused.to_string()
    }

    fn recover(&self, now: u64) -> Vec<Recovery> {
        self.journal.recover(now).expect("recover")
    }

    fn active(&self, id: Uuid) -> bool {
        self.journal.get(id).expect("get").active()
    }

    fn state(&self, id: Uuid) -> State {
        self.journal.get(id).expect("get").state
    }

    fn failed(&self, now: u64) -> Uuid {
        let (id, worker) = self.running(AfterRestart::None);
        worker.fail(name("no-space"), now).expect("fail");
        id
    }

    fn succeeded(&self, now: u64) -> Uuid {
        let (id, worker) = self.running(AfterRestart::None);
        worker.succeed(now).expect("succeed");
        id
    }

    fn record(&self, id: Uuid) -> PathBuf {
        self.folders.records.join(format!("drives/{id}.json"))
    }

    fn volatile(&self, file: &str) -> PathBuf {
        self.folders.volatile.join("drives").join(file)
    }

    fn rows(&self) -> Vec<Row> {
        read(&self.folders, &[source("drives")])
    }
}

fn name(text: &str) -> Name {
    text.try_into().expect("name")
}

fn progress(done: u64, total: Option<u64>) -> Progress {
    Progress {
        done,
        total,
        unit: Unit::Files,
    }
}

fn draft(id: Uuid, kind: &str, after_restart: AfterRestart) -> Draft {
    Draft {
        id,
        kind: name(kind),
        subject: "Drive in bay 2".try_into().expect("subject"),
        after_restart,
    }
}

fn source(owner: &str) -> Source {
    Source {
        owner: name(owner),
        uid: rustix::process::geteuid().as_raw(),
    }
}
