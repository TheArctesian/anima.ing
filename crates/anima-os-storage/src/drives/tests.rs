use std::{collections::BTreeMap, time::Duration};

use anima_os_disks::{
    condition::{Condition, Health},
    disks::Disk,
    smart::{Kind, Outcome, Reading, SelfTest, TestResult},
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

use super::{
    Cover, Deadline, DriveReport, Role, answers, compose, filesystems,
    place::{Filesystem, Place, is_drive},
};
use crate::{
    Volume,
    btrfs::{Errors, Space},
    protection::{
        compare::Copies,
        cover::{Standing, Work},
        record::{self, Recorded},
        start::Start,
    },
};

mod members;

const SYSTEM: &str = "11111111-1111-4111-8111-111111111111";
const DATA: &str = "22222222-2222-4222-8222-222222222222";
const ALONE: Space = Space {
    total: 100,
    free: 50,
    missing: false,
    mirrored: false,
};

fn disk(path: &str, serial: &str, uuid: &str) -> Disk {
    serde_json::from_value(json!({
        "path": path, "type": "disk", "size": 1000, "model": "Model", "serial": serial, "tran": "sata",
        "children": [{"path": format!("{path}2"), "type": "part", "uuid": uuid,
            "mountpoints": [null, if uuid == SYSTEM { "/persist" } else { "/other" }]}]
    }))
    .expect("a disk")
}

fn system(members: &[(&str, Errors)]) -> Filesystem {
    let members = members
        .iter()
        .map(|(path, errors)| ((*path).to_owned(), *errors))
        .collect();
    Filesystem {
        uuid: SYSTEM.into(),
        role: Role::System,
        members: Some(members),
    }
}

fn good() -> Outcome {
    Outcome::Read(Reading {
        condition: Condition::good(),
        temperature: Some(38),
        wear_percent: Some(4),
        last_test: Some(SelfTest {
            kind: Kind::Short,
            result: TestResult::Passed,
            hours_ago: Some(5),
        }),
    })
}

fn now() -> DateTime<Utc> {
    "2026-12-29T10:00:00Z".parse().expect("a time")
}

fn place<'a>(disks: &'a [Disk], filesystems: &'a [Filesystem], space: Option<Space>) -> Place<'a> {
    Place {
        disks,
        volumes: &[],
        filesystems,
        space,
        standing: standing(Start::Both),
        in_use: Vec::new(),
        recorded: Vec::new(),
    }
}

fn standing(start: Start) -> Standing {
    Standing {
        start,
        work: Work::None,
        copies: Copies::Equal,
    }
}

/// The report on one drive at `now()` plus `days`.
fn read(
    disk: &Disk,
    outcome: Outcome,
    place: &Place,
    earlier: Option<(&DriveReport, i64)>,
) -> DriveReport {
    let at = now() + TimeDelta::days(earlier.map_or(0, |(_, days)| days));
    compose::reading(
        vec![(disk, outcome)],
        place,
        earlier.map(|(report, _)| report),
        at,
    )
}

#[test]
fn one_healthy_system_drive_reads_as_the_page_expects() {
    let disks = [disk("/dev/sda", "SECRET-1", SYSTEM)];
    let mounted = [system(&[("/dev/sda2", Errors::default())])];
    let reading = read(
        &disks[0],
        good(),
        &place(&disks, &mounted, Some(ALONE)),
        None,
    );
    let value = serde_json::to_value(&reading).expect("JSON");
    assert_eq!(value["protection"], json!({"state": "none", "canLose": 0}));
    let drive = &value["drives"][0];
    assert_eq!(
        (
            &drive["role"],
            &drive["health"],
            &drive["reason"],
            &drive["temperatureC"]
        ),
        (&json!("system"), &json!("good"), &json!(null), &json!(38))
    );
    assert_eq!(
        drive["lastTest"],
        json!({"kind": "short", "result": "passed", "at": "2026-12-29T05:00:00Z"})
    );
    assert!(!drive["id"].as_str().expect("an id").contains("SECRET"));
}

#[test]
fn errors_on_the_filesystem_or_unreadable_counters_end_a_good_result() {
    let disks = [disk("/dev/sda", "1", SYSTEM)];
    let damaged = Errors {
        corruption: 1,
        ..Errors::default()
    };
    for (members, health, reason) in [
        (
            Some(BTreeMap::from([("/dev/sda2".to_owned(), damaged)])),
            Health::Watch,
            "damaged-data",
        ),
        (
            Some(BTreeMap::from([("/dev/sdz2".to_owned(), damaged)])),
            Health::Unknown,
            "errors-unreadable",
        ),
        (None, Health::Unknown, "errors-unreadable"),
    ] {
        let mounted = [Filesystem {
            uuid: SYSTEM.into(),
            role: Role::System,
            members,
        }];
        let reading = read(&disks[0], good(), &place(&disks, &mounted, None), None);
        assert_eq!(
            (
                reading.drives[0].health,
                reading.drives[0].reason.as_deref()
            ),
            (health, Some(reason))
        );
        assert_eq!(reading.protection.state, Cover::Unknown);
    }
}

#[test]
fn a_system_drive_that_btrfs_does_not_name_is_never_unused_or_good() {
    let disks = [disk("/dev/sda", "1", SYSTEM), disk("/dev/sdb", "2", SYSTEM)];
    let found = filesystems(&disks, &[], |_| None, |_| None).expect("the mounted filesystem");
    for disk in &disks {
        let reading = read(disk, good(), &place(&disks, &found, None), None);
        let drive = &reading.drives[0];
        assert_eq!(
            (drive.role, drive.health, drive.errors),
            (Role::System, Health::Unknown, None)
        );
        assert_eq!(drive.reason.as_deref(), Some("errors-unreadable"));
    }

    let unnamed = [disk("/dev/sda", "1", "")];
    for answer in [None, SYSTEM.parse().ok()] {
        assert!(filesystems(&unnamed, &[], |_| answer, |_| None).is_err());
    }
}

#[test]
fn a_sleeping_drive_keeps_its_last_answer_for_a_while() {
    let sdb = disk("/dev/sdb", "2", "");
    let nowhere = place(&[], &[], Some(ALONE));
    let first = read(&sdb, Outcome::Asleep, &nowhere, None);
    assert_eq!(
        (first.drives[0].health, first.drives[0].reason.as_deref()),
        (Health::Unknown, Some("asleep"))
    );

    let awake = read(&sdb, good(), &nowhere, None);
    let soon = read(&sdb, Outcome::Asleep, &nowhere, Some((&awake, 1)));
    assert_eq!(
        (soon.drives[0].health, soon.drives[0].temperature_c),
        (Health::Good, None)
    );
    assert_eq!(
        soon.drives[0].health_at.as_deref(),
        Some("2026-12-29T10:00:00Z")
    );
    let late = read(&sdb, Outcome::Asleep, &nowhere, Some((&soon, 20)));
    assert_eq!(late.drives[0].health, Health::Unknown);

    let failing = Outcome::Read(Reading {
        condition: Condition::new(Health::Replace, "smart-failed"),
        temperature: None,
        wear_percent: None,
        last_test: None,
    });
    let bad = read(&sdb, failing, &nowhere, None);
    let later = read(&sdb, Outcome::Asleep, &nowhere, Some((&bad, 20)));
    assert_eq!(later.drives[0].health, Health::Replace);
    let silent = Outcome::Read(Reading {
        condition: Condition::unknown("timed-out"),
        temperature: None,
        wear_percent: None,
        last_test: None,
    });
    let quiet = read(&sdb, silent, &nowhere, Some((&later, 1)));
    assert_eq!(quiet.drives[0].health, Health::Replace);
}

#[test]
fn memory_disks_and_empty_readers_are_not_drives() {
    for (path, kind, size) in [
        ("/dev/zram0", "disk", 10),
        ("/dev/sdc", "disk", 0),
        ("/dev/sr0", "rom", 10),
        ("/dev/mmcblk0boot0", "disk", 10),
    ] {
        let disk = serde_json::from_value(json!({"path": path, "type": kind, "size": size}))
            .expect("a disk");
        assert!(!is_drive(&disk));
    }
    let sda = disk("/dev/sda", "1", SYSTEM);
    assert!(is_drive(&sda));
}

#[test]
fn drives_that_share_a_name_never_take_over_an_earlier_result() {
    let bays = [disk("/dev/sda", "SAME", ""), disk("/dev/sdb", "SAME", "")];
    let nowhere = place(&bays, &[], None);
    let both = |one, two, before| {
        compose::reading(
            vec![(&bays[0], one), (&bays[1], two)],
            &nowhere,
            before,
            now(),
        )
    };
    let one = read(&bays[0], good(), &nowhere, None);
    let now_two = both(Outcome::Asleep, Outcome::Asleep, Some(&one));
    assert!(
        now_two
            .drives
            .iter()
            .all(|drive| drive.health == Health::Unknown)
    );

    let two = both(good(), good(), None);
    let now_one = read(&bays[1], Outcome::Asleep, &nowhere, Some((&two, 0)));
    assert_eq!(now_one.drives[0].health, Health::Unknown);

    let nameless = disk("/dev/sdc", "", "");
    let before = read(&nameless, good(), &nowhere, None);
    let after = read(&nameless, Outcome::Asleep, &nowhere, Some((&before, 0)));
    assert_eq!(after.drives[0].health, Health::Unknown);
}

#[test]
fn drives_that_get_no_time_are_still_in_the_reading() {
    let disks = [disk("/dev/sda", "1", ""), disk("/dev/sdb", "2", "")];
    let deadline = Deadline::after(Duration::from_millis(50));
    let limits = std::cell::RefCell::new(Vec::new());
    let answers = answers(&disks, &deadline, |_, limit| {
        limits.borrow_mut().push(limit);
        std::thread::sleep(limit);
        Outcome::Read(Reading {
            condition: Condition::unknown("timed-out"),
            temperature: None,
            wear_percent: None,
            last_test: None,
        })
    });
    let reading = compose::reading(answers, &place(&disks, &[], None), None, now());
    assert_eq!(reading.drives.len(), 2);
    assert!(limits.borrow()[0] <= Duration::from_millis(50));
    assert_eq!(limits.borrow()[1], Duration::ZERO);
}
