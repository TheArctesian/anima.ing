use super::*;
use crate::model::load::runners::{Results, Trials};
use uuid::Uuid;

fn pending() -> Pending {
    Pending {
        server: Uuid::now_v7(),
        copy: Uuid::now_v7(),
        id: "scope".into(),
        prepared: false,
        primed: false,
        results: Results::default(),
        since: Instant::now(),
    }
}

#[test]
fn one_start_per_grant_and_balanced_restart_order() {
    let mut next = pending();
    assert_eq!(next.step(), Step::Fetch);
    next.prepared = true;
    assert_eq!(next.step(), Step::Prime);
    next.primed = true;
    let ms = Duration::from_millis;
    let run = Trial::new(ms(400), vec![(ms(120), ms(10)); 8]).unwrap();
    for base in [true, false, false, true, true, false] {
        if base {
            assert_eq!(next.step(), Step::Baseline);
            next.results.base.push(run.clone());
        } else {
            assert_eq!(next.step(), Step::Challenger);
            next.results.challenger.push(run.clone());
        }
    }
    assert_eq!(next.step(), Step::Complete);
    assert!(!next.results.wins());
}

#[test]
fn pending_work_requires_an_idle_node_and_a_current_server() {
    let item = pending();
    let (copy, server) = (item.copy, item.server);
    let mut trials = Trials {
        pending: Some(item),
        ..Trials::default()
    };
    assert!(!trials.due(false));
    trials.cancel(Uuid::nil());
    trials.stopped(Uuid::nil());
    assert!(trials.due(true));
    trials.stopped(server);
    assert!(!trials.due(true));
    trials.pending = Some(Pending { copy, ..pending() });
    trials.cancel(copy);
    assert!(!trials.due(true));
}

#[tokio::test]
async fn a_waiting_load_preempts_an_unfinished_comparison() {
    let stop = AtomicBool::new(false);
    let guard = preempt(&stop);
    let request = async {
        tokio::task::yield_now().await;
        stop.store(true, Ordering::Release);
    };
    tokio::time::timeout(Duration::from_secs(2), async {
        tokio::join!(guard, request);
    })
    .await
    .unwrap();
}

fn fixture(dir: &std::path::Path) -> Loads {
    Loads::open(daemon_core::model_work::folders::Folders {
        state: dir.to_owned(),
        models: dir.join("models"),
        runtimes: dir.join("runtimes"),
    })
}

#[test]
fn a_partial_comparison_can_resume_but_cannot_displace_the_router() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    let mut loads = fixture(path);
    let mut p = pending();
    p.prepared = true;
    p.primed = true;
    let ms = Duration::from_millis;
    let run = |n| Trial::new(ms(n), vec![(ms(160), ms(20)); 8]).unwrap();
    p.results.base = vec![run(500); 3];
    p.results.challenger = vec![run(300); 2];
    loads.finish_trial(p, Progress::Interrupted);
    assert_eq!(evidence::decision(path, "scope", now()), None);
    let mut p = loads.trials.pending.take().unwrap();
    assert_eq!(p.step(), Step::Challenger);
    p.results.challenger.push(run(300));
    let copy = p.copy;
    loads.finish_trial(p, Progress::Advanced);
    assert_eq!(evidence::decision(path, "scope", now()), Some(true));
    assert_eq!(evidence::decision(path, "other", now()), None);
    loads.trials.resident = Some((copy, "scope".to_owned()));
    loads.runner_ended(copy, true);
    assert_eq!(evidence::decision(path, "scope", now()), Some(false));
    assert_eq!(evidence::decision(path, "scope", now() + 601), None);
}

#[test]
fn a_reference_miss_outlives_a_temporary_startup_failure() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    let mut loads = fixture(path);
    loads.finish_trial(pending(), Progress::Incompatible);
    assert!(!loads.trials.due(true));
    assert_eq!(evidence::decision(path, "scope", now() + 601), Some(false));
    assert_eq!(evidence::decision(path, "scope", now() + 14 * 86400), None);
}
