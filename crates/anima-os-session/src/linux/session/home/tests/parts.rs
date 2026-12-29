//! How the parts join: a missing part is itself unknown, and never good.
use super::*;
use serde_json::json;
use shape::Level;

#[test]
fn a_healthy_machine_is_ok_and_says_what_was_not_checked() {
    let home = home(healthy());
    let health = home.health.value().expect("health");
    assert_eq!(health.level, Level::Ok);
    assert_eq!(health.not_checked, ["backups"]);
}

#[test]
fn a_required_part_that_was_not_read_is_never_ok() {
    type Lose = fn(&mut Parts);
    let losses: [(&str, Lose); 4] = [
        ("readings", |parts| parts.readings = failed_part()),
        ("apps", |parts| parts.apps = failed_part()),
        ("drives", |parts| parts.drives = failed_part()),
        ("updates", |parts| parts.updates = failed_part()),
    ];
    for (name, lose) in losses {
        let mut parts = healthy();
        lose(&mut parts);
        let home = home(parts);
        let health = home.health.value().expect("health");
        assert_eq!(health.level, Level::Unknown, "{name}");
        assert!(health.not_checked.contains(&name.to_owned()), "{name}");
        assert!(!home.needs_you.value().expect("needs").complete, "{name}");
    }
}

#[test]
fn an_old_value_is_shown_as_old_and_is_not_ok() {
    let before = healthy();
    let mut parts = healthy();
    parts.apps = failed_part();
    let parts = parts.or_last(Some(&before));
    assert!(matches!(&parts.apps, Part::Stale { at: AT, value } if value.running == 1));
    assert_eq!(level(parts), Level::Unknown);
}

#[test]
fn each_part_that_is_lost_keeps_its_last_need() {
    let mut before = healthy();
    if let Part::Known { value, .. } = &mut before.apps {
        value.unhealthy = 1;
    }
    if let Part::Known { value, .. } = &mut before.drives {
        value.disks[0].health = DiskHealth::Missing;
    }
    if let Part::Known { value, .. } = &mut before.agents {
        value.waiting = 1;
    }
    if let Part::Known { value, .. } = &mut before.jobs {
        value.attention = value.active.clone();
    }
    if let Part::Known { value, .. } = &mut before.updates {
        value.boot = Boot::Fallback;
    }
    if let Part::Known { value, .. } = &mut before.work {
        value.admission = Admission::Held;
    }
    let ids = |home: Home| {
        let needs = home.needs_you.value().expect("needs");
        let ids: Vec<_> = needs.items.iter().map(|need| need.id.clone()).collect();
        (ids, needs.complete)
    };
    let (all, complete) = ids(home(before.clone()));
    assert_eq!((all.len(), complete), (6, true));
    let lost = Parts {
        readings: failed_part(),
        apps: failed_part(),
        drives: failed_part(),
        agents: failed_part(),
        jobs: failed_part(),
        updates: failed_part(),
        work: failed_part(),
        backups: failed_part(),
    };
    assert_eq!(ids(home(lost.or_last(Some(&before)))), (all, false));
}

#[test]
fn a_problem_outranks_what_is_unknown() {
    let mut parts = healthy();
    parts.readings = failed_part();
    if let Part::Known { value, .. } = &mut parts.drives {
        value.disks[0].health = DiskHealth::Missing;
    }
    assert_eq!(level(parts), Level::Problem);
}

#[test]
fn unknown_drive_health_and_volumes_are_named_as_not_checked() {
    let mut parts = healthy();
    if let Part::Known { value, .. } = &mut parts.drives {
        value.disks[0].health = DiskHealth::Unknown;
        value.volumes = None;
    }
    let home = home(parts);
    let health = home.health.value().expect("health");
    assert_eq!(
        health.not_checked,
        ["drive-health", "data-volumes", "backups"]
    );
    assert!(!home.needs_you.value().expect("needs").complete);
}

#[test]
fn a_waiting_agent_that_was_not_counted_leaves_the_needs_incomplete() {
    let home = Home::of(healthy(), &seen(false), "homebox".to_owned(), AT);
    assert!(!home.needs_you.value().expect("needs").complete);
}

#[tokio::test(start_paused = true)]
async fn a_part_that_hangs_or_fails_is_only_itself_unknown() {
    let started = tokio::time::Instant::now();
    let (hung, failed, read) = tokio::join!(
        within(std::future::pending::<Result<Part<u8>>>()),
        within(async { Err::<Part<u8>, _>(Error::Refused("no")) }),
        within(async { Ok(part(7_u8)) }),
    );
    assert!(started.elapsed() < Duration::from_secs(10));
    for lost in [hung, failed] {
        assert!(matches!(
            lost,
            Part::Unavailable {
                reason: Reason::Failed
            }
        ));
    }
    assert!(matches!(read, Part::Known { value: 7, .. }));
}

#[test]
fn a_home_that_is_too_large_drops_applications_and_counts_them() {
    let mut parts = healthy();
    if let Part::Known { value, .. } = &mut parts.apps {
        value.items = (0..64)
            .map(|at| App {
                id: format!("container:{at}"),
                name: "\u{1f4be}".repeat(500),
                state: AppState::Running,
            })
            .collect();
    }
    let home = bounded(home(parts)).expect("home");
    assert!(serde_json::to_vec(&home).expect("text").len() <= MOST_BYTES);
    let apps = &home["apps"]["value"];
    let kept = apps["items"].as_array().expect("items").len();
    assert_eq!(apps["more"], 64 - kept);
}

#[test]
fn the_working_agents_are_never_claimed_as_counted() {
    let attention = json!({"entries":[{"waitingThreads":2},{"waitingThreads":1}],"complete":true});
    let (agents, waiting_counted) = agents(&attention).expect("agents");
    assert_eq!((agents.waiting, agents.complete), (3, false));
    assert!(waiting_counted);
    assert!(super::agents(&json!({"entries":[{}],"complete":true})).is_err());
}

#[test]
fn text_of_other_programs_loses_what_could_mislead() {
    assert_eq!(shape::plain(" a\u{202e}b\nc ", 64).as_deref(), Some("abc"));
    assert_eq!(shape::plain("abcdef", 3).as_deref(), Some("abc"));
    assert_eq!(shape::plain("\u{7}", 3), None);
}
