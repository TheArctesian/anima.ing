use super::*;
use serde_json::json;
use shape::Level;

/// An answer of the program from its own samples. `None` only in the Nix build, when the package
/// of the session does not hold the backup program.
fn sample(name: &str) -> Option<Value> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../anima-os-backup");
    if !folder.exists() {
        return None;
    }
    let path = folder.join(format!("samples/status-{name}.json"));
    let text = std::fs::read_to_string(path).expect("sample");
    let mut reply: Value = serde_json::from_str(&text).expect("sample");
    Some(reply["data"].take())
}

fn with(answer: Result<Value>) -> Home {
    let backups = Backups::of(answer);
    let mut parts = healthy();
    parts.backups = backups.part;
    let seen = Seen {
        waiting_counted: true,
        backup_needs: backups.needs,
    };
    Home::of(parts, &seen, "homebox".to_owned(), AT)
}

/// The needs, the level, whether the backups were not checked, and whether the needs are all.
fn view(home: &Home) -> (Vec<&str>, Level, bool, bool) {
    let needs = home.needs_you.value().expect("needs");
    let health = home.health.value().expect("health");
    let open = health.not_checked.contains(&"backups".to_owned());
    let ids = needs.items.iter().map(|need| &*need.id).collect();
    (ids, health.level, open, needs.complete)
}

#[test]
fn each_state_of_the_program_shows_what_a_person_must_do() {
    let (ok, attention) = (Level::Ok, Level::Attention);
    let rows = [
        ("healthy", None, ok, false),
        ("running", None, ok, false),
        ("away", None, ok, true),
        ("no-place", None, ok, true),
        ("needs-key", Some("backup-needs-person"), attention, true),
        ("late", Some("backup-late"), attention, true),
        ("clock-behind", Some("backup-failed"), attention, true),
        ("partly-tested", None, ok, false),
        ("not-tested", None, ok, true),
        ("test-failed", Some("backup-test-failed"), attention, true),
        ("failed", Some("backup-failed"), attention, true),
        ("incomplete", Some("backup-incomplete"), attention, true),
        ("needs-person", Some("backup-needs-person"), attention, true),
    ];
    for (name, need, level, open) in rows {
        let Some(status) = sample(name) else { return };
        let word = status["state"].clone();
        let home = with(Ok(status));
        let expected = (need.into_iter().collect(), level, open, true);
        assert_eq!(view(&home), expected, "{name}");
        let part = serde_json::to_value(&home.parts.backups).expect("part");
        assert_eq!(part["state"], "known", "{name}");
        let word = if name == "test-failed" {
            json!("test_failed")
        } else {
            word
        };
        assert_eq!(part["value"]["state"], word, "{name}");
    }
}

fn status(top: &str, row: &str) -> Value {
    json!({"state":top,"schedule":{"nextAt":9},"places":[],"notCovered":[],
        "things":[{"thing":"server","state":row,"copiedAt":AT - 60}]})
}

#[test]
fn a_state_that_is_not_known_or_not_read_is_never_good() {
    for answer in [
        Ok(status("splendid", "ok")),
        Ok(status("ok", "splendid")),
        Ok(json!({"state":"ok"})),
        Err(Error::Refused("no")),
    ] {
        let home = with(answer);
        assert_eq!(view(&home), (Vec::new(), Level::Ok, true, false));
        assert!(matches!(home.parts.backups, Part::Unavailable { .. }));
    }
    assert!(!view(&with(Ok(status("ok", "ok")))).2);
}

#[tokio::test]
async fn a_system_without_the_program_cannot_make_backups() {
    let absent = Program {
        backup: "/nonexistent/anima-os-backup",
        ..Program::INSTALLED
    };
    let home = with(backup_status(&absent, 5).await);
    let part = serde_json::to_value(&home.parts.backups).expect("part");
    assert_eq!(part, json!({"state":"unsupported"}));
    assert_eq!(view(&home), (Vec::new(), Level::Ok, true, true));
}

#[test]
fn a_place_that_waits_for_a_person_is_one_need() {
    for place in [
        json!({"state":"needs_key"}),
        json!({"cleanup":{"state":"held"}}),
    ] {
        let mut status = status("ok", "ok");
        status["places"] = json!([place]);
        assert_eq!(view(&with(Ok(status))).0, ["backup-needs-person"]);
        let mut status = self::status("needs_person", "needs_person");
        status["places"] = json!([place]);
        assert_eq!(view(&with(Ok(status))).0, ["backup-needs-person"]);
    }
}

#[test]
fn a_cleanup_that_waits_for_the_clock_is_no_need() {
    for (reason, needs) in [
        (json!("clock_behind"), 0),
        (json!("clock_not_set"), 0),
        (json!("changed_a_lot"), 1),
        (Value::Null, 1),
    ] {
        let mut status = status("ok", "ok");
        status["places"] = json!([{"cleanup":{"state":"held","reason":reason}}]);
        assert_eq!(view(&with(Ok(status))).0.len(), needs, "{reason}");
    }
}

#[test]
fn only_a_copy_of_the_last_two_days_counts_as_checked() {
    for (at, open) in [
        (json!(AT - 47 * 3600), false),
        (json!(AT - 49 * 3600), true),
        (json!(AT + 60), true),
        (Value::Null, true),
    ] {
        let mut status = status("ok", "ok");
        status["things"][0]["copiedAt"] = at;
        assert_eq!(view(&with(Ok(status))).2, open);
    }
}

#[test]
fn a_failed_backup_job_is_told_once() {
    let needs = |kind: &str, state: &str| {
        let backups = Backups::of(Ok(status(state, state)));
        let mut parts = healthy();
        if let Part::Known { value, .. } = &mut parts.jobs {
            let mut job = value.active.remove(0);
            kind.clone_into(&mut job.kind);
            job.state = JobState::Failed;
            value.attention.push(job);
        }
        let seen = Seen {
            waiting_counted: true,
            backup_needs: backups.needs,
        };
        let home = Home::of(parts, &seen, "homebox".to_owned(), AT);
        view(&home).0.join(" ")
    };
    for covered in ["backup", "backup-test", "backup-cleanup"] {
        assert_eq!(needs(covered, "failed"), "backup-failed");
    }
    let both = "job-attention backup-failed";
    assert_eq!(needs("backup-restore", "failed"), both);
    assert_eq!(needs("replace", "failed"), both);
    // Nothing else tells of a failed restore while the copies are fine.
    assert_eq!(needs("backup-restore", "ok"), "job-attention");
}

#[test]
fn the_time_and_the_count_never_claim_too_much() {
    let part = |things: Value, gaps: Value| {
        let mut status = status("ok", "ok");
        status["things"] = things;
        status["notCovered"] = gaps;
        let home = with(Ok(status));
        let copies = home.parts.backups.value().expect("copies").clone();
        (copies.copied_at, copies.next_at, copies.not_covered)
    };
    let row = |thing: &str, at: Option<u64>| json!({"thing":thing,"state":"ok","copiedAt":at});
    let gap = |kind: &str, why: &str, names: Value| json!({"kind":kind,"why":why,"names":names});
    let yet = "not_backed_up_yet";
    let things = json!([row("a", Some(3)), row("a", Some(8)), row("b", Some(6))]);
    let gaps = json!([
        gap("apps", yet, json!(["x", "y"])),
        gap("machines", yet, json!([])),
        gap("folders", "in_removed", json!(["z"])),
    ]);
    assert_eq!(part(things, gaps), (Some(6), Some(9), Some(2)));
    let things = json!([row("a", Some(3)), row("b", None)]);
    let gaps = json!([
        gap("apps", yet, json!(["x"])),
        gap("machines", yet, Value::Null)
    ]);
    assert_eq!(part(things, gaps), (None, Some(9), None));
}

#[test]
fn a_failed_read_keeps_the_last_needs_and_counts_as_not_checked() {
    let read = |answer: Result<Value>| {
        let backups = Backups::of(answer);
        let mut parts = healthy();
        parts.backups = backups.part;
        let seen = Seen {
            waiting_counted: true,
            backup_needs: backups.needs,
        };
        (parts, seen)
    };
    let summary = |(parts, seen): &(Parts, Seen)| {
        let home = Home::of(parts.clone(), seen, "homebox".to_owned(), AT);
        let (ids, level, open, complete) = view(&home);
        (ids.join(" "), level, open, complete)
    };
    let unread = || read(Err(Error::Refused("no")));
    for (state, need) in [
        ("failed", "backup-failed"),
        ("late", "backup-late"),
        ("needs_person", "backup-needs-person"),
    ] {
        let mut last = read(Ok(status(state, state)));
        // A second failed read must not lose what the first one kept.
        for _ in 0..2 {
            last = or_last(unread(), Some(&last));
            assert!(matches!(last.0.backups, Part::Stale { .. }));
            assert_eq!(
                summary(&last),
                (need.to_owned(), Level::Attention, true, false)
            );
        }
        let good = or_last(read(Ok(status("ok", "ok"))), Some(&last));
        assert_eq!(summary(&good), (String::new(), Level::Ok, false, true));
    }
    let good = read(Ok(status("ok", "ok")));
    let old = or_last(unread(), Some(&good));
    assert_eq!(summary(&old), (String::new(), Level::Ok, true, false));
}

#[test]
fn a_failed_test_comes_after_the_worse_states_and_before_the_others() {
    let shown = |state: &str, place: &str| {
        let mut status = status(state, "ok");
        status["places"] = json!([{"state":place,"test":{"state":"failed"}}]);
        let home = with(Ok(status));
        serde_json::to_value(&home.parts.backups).expect("part")["value"]["state"].clone()
    };
    for worse in ["not_set_up", "needs_person", "failed", "incomplete", "late"] {
        assert_eq!(shown(worse, "ready"), worse);
    }
    for other in ["target_away", "not_tested", "running", "waiting", "ok"] {
        assert_eq!(shown(other, "ready"), "test_failed");
    }
    assert_eq!(shown("ok", "needs_key"), "ok");
}
