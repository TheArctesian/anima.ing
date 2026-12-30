//! Each state that the files of a job can be in: what a person sees, and what each request answers.
use std::fs::{self, File};

use serde_json::{Value, json};
use uuid::Uuid;

use super::{age, world};
use crate::world::World;

/// What the files of a job say. A unit is there when its mark is fresh or it has the lock of its
/// run.
#[derive(Clone, Copy, Debug)]
struct Cell {
    phase: &'static str,
    journal: &'static str,
    wanted: bool,
    cancelled: bool,
    /// `None`: no mark. `Some(false)`: an old one.
    fresh: Option<bool>,
    locked: bool,
}

struct Table {
    world: World,
    job: Uuid,
    other: Uuid,
}

impl Table {
    fn new() -> Self {
        let world = world();
        let (job, other) = (world.ready(&["share/v"]), world.ready(&["share/v"]));
        Self { world, job, other }
    }

    fn edit(&self, path: &str, edit: impl Fn(&mut Value)) {
        let mut text = serde_json::from_str(&self.world.read(path)).unwrap();
        edit(&mut text);
        self.world.write(path, text.to_string());
    }

    /// Make the files so, and send one request. `other`: approve the other job.
    fn ask(&self, cell: Cell, words: &str) -> String {
        let (world, job) = (&self.world, self.job);
        let own = world.read(&format!("state/{job}.json"));
        let other = world.read(&format!("state/{}.json", self.other));
        for name in ["pause", "cancel"] {
            let _ = fs::remove_file(world.path(&format!("state/{job}.{name}")));
        }
        for name in ["launched", "cancel"] {
            let _ = fs::remove_file(world.path(&format!("run/{job}.{name}")));
        }
        self.edit(&format!("state/{job}.json"), |record| {
            record["phase"] = json!({ "step": cell.phase });
            record["wanted"] = json!(cell.wanted);
        });
        self.edit(&format!("persist-jobs/bring-over/{job}.json"), |row| {
            row["state"] = json!(cell.journal.trim_start_matches("lost "));
            row["cancelRequested"] = json!(cell.cancelled);
        });
        let hold = |path: String| {
            let held = File::create(world.path(&path)).unwrap();
            held.lock().unwrap();
            held
        };
        let _worker =
            (cell.journal == "running").then(|| hold(format!("run-jobs/bring-over/{job}.lock")));
        let _run = cell.locked.then(|| hold(format!("run/{job}.run")));
        if let Some(fresh) = cell.fresh {
            world.write(&format!("run/{job}.launched"), "");
            if !fresh {
                age(world, job);
            }
        }
        let code = |answer: anima_os_bring_over::Result<Value>| {
            answer.map_or_else(|error| error.code().to_owned(), |_| "ok".into())
        };
        let answer = match words {
            "state" => world.state(job),
            "other" => code(world.change("approve", self.other)),
            _ => code(world.change(words, job)),
        };
        world.write(&format!("state/{job}.json"), own);
        world.write(&format!("state/{}.json", self.other), other);
        answer
    }

    /// `with` and `without` a unit: what is shown, and the answers to approve, pause, resume and
    /// the approval of another job.
    fn check(&self, (phase, journal, wanted, cancelled): Files, with: Answers, without: Answers) {
        for fresh in [None, Some(false), Some(true)] {
            for locked in [false, true] {
                let cell = Cell {
                    phase,
                    journal,
                    wanted,
                    cancelled,
                    fresh,
                    locked,
                };
                let there = locked || fresh == Some(true);
                let words = ["state", "approve", "pause", "resume", "other"];
                let found = words.map(|words| self.ask(cell, words));
                assert_eq!(found, if there { with } else { without }, "{cell:?}");
                assert_eq!(self.ask(cell, "dismiss"), "not_ready", "{cell:?}");
                assert_eq!(self.ask(cell, "cancel"), "ok", "{cell:?}");
            }
        }
    }
}

/// The phase of the record, the state of the journal, whether a person wants the work, and whether
/// a person cancelled it.
type Files = (&'static str, &'static str, bool, bool);
type Answers = [&'static str; 5];

const NO: &str = "not_ready";
const CHECKING: Answers = ["checking", NO, NO, NO, "ok"];
const COPYING: Answers = ["copying", NO, "ok", NO, "busy"];
/// Its unit works, and not on a copy that a person wants.
const LEAVING: Answers = ["copying", NO, NO, NO, "ok"];
const READY: Answers = ["ready", "ok", NO, NO, "ok"];
const PAUSED: Answers = ["paused", NO, NO, "ok", "ok"];
const INTERRUPTED: Answers = ["interrupted", NO, NO, "ok", "ok"];
/// Only the cancel can be asked again.
const STOPPED: Answers = ["interrupted", NO, NO, NO, "ok"];

#[test]
fn what_each_job_shows_and_answers() {
    let table = Table::new();
    for journal in ["queued", "lost running", "interrupted"] {
        for wanted in [true, false] {
            for phase in ["checking", "ready"] {
                table.check((phase, journal, wanted, false), CHECKING, INTERRUPTED);
                table.check((phase, journal, wanted, true), CHECKING, STOPPED);
            }
        }
        table.check(("copying", journal, true, false), COPYING, INTERRUPTED);
        table.check(("copying", journal, true, true), COPYING, STOPPED);
        table.check(("copying", journal, false, false), LEAVING, INTERRUPTED);
        table.check(("copying", journal, false, true), LEAVING, STOPPED);
    }
    // The worker holds its own lock, so nothing else counts.
    for (wanted, cancelled) in [(true, false), (true, true), (false, false), (false, true)] {
        for phase in ["checking", "ready"] {
            table.check((phase, "running", wanted, cancelled), CHECKING, CHECKING);
        }
        let copies = if wanted { COPYING } else { LEAVING };
        table.check(("copying", "running", wanted, cancelled), copies, copies);
    }
    // A job that rests needs no unit.
    table.check(("checking", "waiting", false, false), PAUSED, PAUSED);
    table.check(("ready", "waiting", false, false), READY, READY);
    table.check(("copying", "waiting", false, false), PAUSED, PAUSED);
    for phase in ["checking", "ready"] {
        table.check((phase, "waiting", true, false), CHECKING, INTERRUPTED);
        table.check((phase, "waiting", true, true), CHECKING, STOPPED);
        table.check((phase, "waiting", false, true), CHECKING, STOPPED);
    }
    table.check(("copying", "waiting", true, false), COPYING, INTERRUPTED);
    table.check(("copying", "waiting", true, true), COPYING, STOPPED);
    table.check(("copying", "waiting", false, true), LEAVING, STOPPED);
}
