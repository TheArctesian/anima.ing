//! "Back up now": every thing as one job.
use std::{fs, thread, time::Duration};

use anima_os_backup::{
    Failure, Reason,
    answer::{Health, Runs},
    work::Answered,
};
use anima_os_jobs::{Journal, Name, Record, State};
use serde_json::Value;
use uuid::Uuid;

use super::world::{BLUE, World};
use crate::real::wait_until;

fn run_all(world: &World, place: Uuid, job: Uuid) -> Result<Answered<Runs>, Failure> {
    world.with(|backup| backup.run_all(place, Some(job)))
}

fn done(answer: Answered<Runs>) -> Runs {
    match answer {
        Answered::Done(runs) => runs,
        Answered::Same(same) => panic!("{same:?}"),
    }
}

fn record(world: &World, job: Uuid) -> Record {
    let all = Journal::open(&world.paths.jobs, Name::try_from("backup").unwrap()).unwrap();
    all.get(job).unwrap()
}

#[test]
fn everything_is_copied_as_one_job() {
    let Some(world) = World::new("back up now", "") else {
        return;
    };
    world.folder("Photos", &[("a", "a")]);
    world.folder("Films", &[("b", "b")]);
    let (place, _) = world.ready_place();
    let job = Uuid::now_v7();
    let runs = done(run_all(&world, place, job).unwrap()).runs;
    assert_eq!(runs.len(), 3);
    assert!(
        runs.iter()
            .all(|run| run.job == Some(job) && run.reason.is_none())
    );
    let record = record(&world, job);
    assert_eq!(record.kind.as_str(), "backup");
    assert_eq!(record.state, State::Succeeded);
    let copies = world.copies().copies;
    assert!(copies.iter().all(|copy| copy.asked && copy.complete));

    let again = run_all(&world, place, job).unwrap();
    assert!(matches!(again, Answered::Same(_)));
    assert_eq!(world.copies().copies.len(), 3);
}

#[test]
fn a_thing_that_fails_does_not_hold_back_the_next() {
    // The first copy fails, which is that of the server settings, and the seventh.
    let broken = r#"case "$*" in *" backup "*)
        echo >> "$here/count"
        case $(wc -l < "$here/count" | tr -d ' ') in 1|7) exit 1;; esac;; esac"#;
    let Some(world) = World::new("one fails", broken) else {
        return;
    };
    world.folder("Photos", &[("a", "a")]);
    let (place, _) = world.ready_place();
    let job = Uuid::now_v7();
    let runs = done(run_all(&world, place, job).unwrap()).runs;
    let stored: Vec<_> = runs.iter().map(|run| run.reason.is_none()).collect();
    assert_eq!(stored, [false, true]);
    assert_eq!(record(&world, job).state, State::Failed);

    world
        .nested
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let job = Uuid::now_v7();
    run_all(&world, place, job).unwrap();
    assert_eq!(record(&world, job).error.unwrap().as_str(), "incomplete");

    world.folder("Films", &[("b", "b")]);
    let job = Uuid::now_v7();
    let runs = done(run_all(&world, place, job).unwrap()).runs;
    let reasons: Vec<_> = runs.iter().map(|run| run.reason).collect();
    assert_eq!(reasons[..2], [None, Some(Reason::Incomplete)]);
    let worst = reasons[2].unwrap();
    assert_ne!(worst, Reason::Incomplete);
    let error = record(&world, job).error.unwrap();
    assert_eq!(error.as_str(), worst.word().replace('_', "-"));
}

#[test]
fn it_can_be_cancelled_and_says_how_far_it_is() {
    // The second copy waits until somebody stops it.
    let slow = r#"case "$*" in *" backup "*) if [ -e "$here/first" ]; then
        echo '{"message_type":"status","percent_done":0,"total_bytes":5,"bytes_done":0}'
        sleep 1.2
        echo '{"message_type":"status","percent_done":0,"total_bytes":5,"bytes_done":1}'
        touch "$here/started"; trap 'exit 130' INT
        n=0; while [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); done; exit 1
    fi; touch "$here/first";; esac"#;
    let Some(world) = World::new("cancel all", slow) else {
        return;
    };
    world.folder("Photos", &[("a", "a")]);
    world.folder("Films", &[("b", "b")]);
    let (place, _) = world.ready_place();
    let job = Uuid::now_v7();
    let failure = thread::scope(|scope| {
        let working = scope.spawn(|| run_all(&world, place, job));
        wait_until("start of the copy", || {
            world.root.join("bin/started").exists()
        });
        thread::sleep(Duration::from_millis(200));
        half_way(&world, place, job);
        world.with(|backup| backup.cancel(job)).unwrap();
        working.join().unwrap()
    });
    assert_eq!(failure.unwrap_err().reason, Reason::Cancelled);
    assert_eq!(record(&world, job).state, State::Cancelled);
    assert_eq!((world.copies().copies.len(), world.points()), (1, 0));
}

fn half_way(world: &World, place: Uuid, job: Uuid) {
    let status = world.with(|backup| backup.status()).unwrap();
    let running = status.things.iter().filter(|row| row.job.is_some());
    let running: Vec<_> = running.map(|row| (&*row.name, row.state)).collect();
    assert_eq!(running, [("Photos", Health::Running)]);
    let same = run_all(world, place, job).unwrap();
    assert!(matches!(same, Answered::Same(_)));
    let other = run_all(world, place, Uuid::now_v7());
    assert_eq!(other.unwrap_err().reason, Reason::Busy);
    let far = serde_json::json!({ "done": 1, "total": 3, "unit": "things" });
    assert_eq!(progress(world, job), Some(far));
}

fn progress(world: &World, job: Uuid) -> Option<Value> {
    let mut folders = vec![world.paths.jobs.volatile.clone()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let saved: Option<Value> = serde_json::from_slice(&fs::read(&path).unwrap()).ok();
            let saved = saved.and_then(|saved| saved.get("progress").cloned());
            if saved.is_some() && path.to_str().unwrap().contains(&job.to_string()) {
                return saved;
            }
        }
    }
    None
}

#[test]
fn a_drive_that_is_away_fails_the_whole_job() {
    let Some(world) = World::new("all away", "") else {
        return;
    };
    let (place, _) = world.ready_place();
    world.unplug(BLUE);
    let job = Uuid::now_v7();
    let failure = run_all(&world, place, job).unwrap_err();
    assert_eq!(failure.reason, Reason::TargetAway);
    assert_eq!(record(&world, job).error.unwrap().as_str(), "target-away");
    assert_eq!(world.state(), Health::TargetAway);
}
