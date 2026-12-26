//! Which rows a brief keeps, and what it says about the others.

use super::*;

#[test]
fn prb_009_a_long_list_or_text_is_cut_and_the_brief_says_so() {
    let mut facts = facts();
    facts.checks[0].beats[0].message = Some("x".repeat(5_000));
    facts.changes = (0..45)
        .map(|index| Change {
            at: ago(index),
            actor: "you".to_owned(),
            action: format!("change-{index}"),
            detail: String::new(),
        })
        .rev()
        .collect();
    let brief = brief(facts, now());
    assert_eq!(brief.changes.len(), 40);
    assert_eq!(brief.changes[0].entry.action, "change-0", "newest first");
    assert_eq!(brief.gaps, ["5 more changes are not shown."]);
    assert!(
        brief.problems[0]
            .message
            .as_ref()
            .is_some_and(|m| m.ends_with("… (cut)"))
    );
}

#[test]
fn prb_009_equal_entries_are_one_row_that_says_how_many_and_since_when() {
    let mut facts = facts();
    let start = |minutes| Change {
        at: ago(minutes),
        actor: "you".to_owned(),
        action: "start session".to_owned(),
        detail: String::new(),
    };
    facts.changes = (1..=60).map(start).collect();
    facts.changes.push(Change {
        action: "update device".to_owned(),
        ..start(90)
    });
    let brief = brief(facts, now());
    let rows: Vec<_> = (brief.changes.iter())
        .map(|row| {
            (
                row.entry.action.as_str(),
                row.times,
                row.entry.at,
                row.first_at,
            )
        })
        .collect();
    let expected = [
        ("start session", 60, ago(1), ago(60)),
        ("update device", 1, ago(90), ago(90)),
    ];
    assert_eq!(rows, expected);
    assert_eq!(brief.gaps, [] as [String; 0]);
    assert!(for_person(&brief).contains("start session (60 times since"));
}

#[test]
fn prb_009_a_metric_that_was_zero_all_day_is_named_and_takes_no_row() {
    let mut facts = facts();
    let series = |label: &str, value| Series {
        name: "NETWORK_IN_BPS".to_owned(),
        label: label.to_owned(),
        unit: "B/s".to_owned(),
        readings: vec![Reading { at: ago(5), value }],
    };
    facts.metrics = vec![series("eno1", 0.0), series("wlan0", 7.0)];
    let brief = brief(facts, now());
    assert_eq!(brief.metrics.len(), 1);
    assert_eq!(
        brief.gaps,
        ["1 metrics were 0 for the whole day: NETWORK_IN_BPS eno1"]
    );
    assert!(for_person(&brief).contains("Fullest disk: / is 97.0 % full now"));
}

#[test]
fn prb_009_a_device_with_no_disk_space_says_so() {
    let mut facts = facts();
    facts.device.disk = None;
    let brief = brief(facts, now());
    let gap = "The hub has no disk space of this device: a disk can be full.";
    assert_eq!(brief.gaps, [gap]);
    let text = for_person(&brief);
    assert!(text.contains(gap) && !text.contains("Fullest disk"));
}
