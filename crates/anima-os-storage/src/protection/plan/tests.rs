use super::*;
use anima_os_disks::release;
use serde_json::{Value, json};

const GIB: u64 = 1024 * 1024 * 1024;
const SYSTEM: &str = "11111111-1111-4111-8111-111111111111";
const DATA: &str = "22222222-2222-4222-8222-222222222222";

fn disk(value: Value) -> Disk {
    serde_json::from_value(value).expect("a disk")
}

/// The drives as `disks::inventory` gives them, with what links them.
fn listed(drives: Vec<Value>) -> Vec<Disk> {
    let mut disks = drives.into_iter().map(disk).collect::<Vec<_>>();
    release::annotate(&mut disks);
    disks
}

/// The drive of the running system.
fn running(label: &str) -> Value {
    let mut drive = installed("/dev/sda", "ONE", label);
    drive["children"][1]["mountpoints"] = json!(["/persist"]);
    drive
}

fn installed(path: &str, serial: &str, label: &str) -> Value {
    json!({"path": path, "type": "disk", "size": 100 * GIB, "model": "M", "serial": serial,
        "ptuuid": serial, "children": [
        {"path": format!("{path}1"), "type": "part", "partn": 1, "fstype": "vfat", "label": label,
            "uuid": "AAAA-BBBB"},
        {"path": format!("{path}2"), "type": "part", "partn": 2, "fstype": "btrfs",
            "label": "ANIMA_OS", "uuid": SYSTEM}]})
}

fn blank(serial: &str) -> Value {
    json!({"path": "/dev/sdb", "type": "disk", "size": 200 * GIB, "model": "N", "serial": serial})
}

fn member(devid: u64, path: &str, working: bool) -> Member {
    Member {
        devid,
        bytes: if working { 98 * GIB } else { 0 },
        path: working.then(|| path.to_owned()),
        working,
    }
}

/// One installed drive and a blank one.
fn facts(wanted: Value) -> Facts {
    Facts {
        disks: listed(vec![running("ANIMA_EFI"), wanted]),
        volumes: Vec::new(),
        start: Start::Single,
        rule: true,
        filesystem: Filesystem {
            uuid: SYSTEM.parse().expect("a UUID"),
            members: vec![member(1, "/dev/sda2", true)],
        },
        chunks: Chunks {
            used: 50 * GIB,
            mirrored: false,
        },
        wanted: Health::Good,
        in_use: Health::Good,
        recorded: Vec::new(),
    }
}

/// The same after the second drive went away.
fn degraded(wanted: Value) -> Facts {
    let mut facts = facts(wanted);
    facts.start = Start::Alone("ONE".into());
    facts.filesystem.members.push(member(2, "/dev/sdb2", false));
    facts.recorded = vec![Recorded {
        devid: 2,
        model: None,
        serial: Some("TWO".into()),
        bytes: 98 * GIB,
    }];
    facts
}

fn plan(kind: Kind, facts: &Facts) -> Result<Draft, &'static str> {
    let id = drives::drive_id(&facts.disks[1]);
    draft(kind, &id, facts).map_err(|refusal| refusal.code)
}

fn refused(kind: Kind, facts: &Facts, code: &str) {
    assert_eq!(plan(kind, facts).err(), Some(code));
}

#[test]
fn a_blank_drive_becomes_the_second_one_and_the_plan_says_what_it_gives() {
    let draft = plan(Kind::Protect, &facts(blank("TWO"))).expect("a plan");
    assert_eq!(draft.holds, Holds::Nothing);
    assert_eq!(draft.basis.replaces, None);
    assert_eq!(draft.basis.boot_label, "ANIMA_EFI2");
    assert_eq!(draft.room.usable, 98 * GIB);
    assert_eq!(draft.warnings, ["space-unused"]);
}

#[test]
fn an_old_copy_may_take_its_place_again() {
    let facts = degraded(installed("/dev/sdb", "TWO", "ANIMA_EFI2"));
    let draft = plan(Kind::Replace, &facts).expect("a plan");
    assert_eq!(draft.holds, Holds::OldCopy);
    assert_eq!(draft.basis.replaces, Some(2));
    assert!(space::bytes(draft.system_mib) >= 98 * GIB);
}

#[test]
fn an_old_copy_that_something_still_needs_is_refused() {
    let old = || installed("/dev/sdb", "TWO", "ANIMA_EFI2");
    let mut working = degraded(old());
    working.filesystem.members[1] = member(2, "/dev/sdb2", true);
    refused(Kind::Replace, &working, "nothing-missing");
    working.filesystem.members[1].devid = 0;
    working.filesystem.members[1].working = false;
    assert!(plan(Kind::Replace, &working).is_err());
    let mut third = degraded(old());
    let other = installed("/dev/sdc", "THREE", "ANIMA_EFI2");
    third.disks = listed(vec![running("ANIMA_EFI"), old(), other]);
    refused(Kind::Replace, &third, "pool-member");
    for kind in ["lvm", "raid1"] {
        let mut stacked = old();
        stacked["children"][1]["children"] = json!([{"path": "/dev/mapper/x", "type": kind}]);
        refused(Kind::Replace, &degraded(stacked), "pool-member");
    }
    // Turning protection on never erases a drive with the filesystem of the system.
    refused(Kind::Protect, &facts(old()), "pool-member");
}

#[test]
fn the_boot_label_is_the_one_that_the_working_drive_does_not_use() {
    let mut facts = degraded(blank("NEW"));
    facts.disks = listed(vec![running("ANIMA_EFI2"), blank("NEW")]);
    let draft = plan(Kind::Replace, &facts).expect("a plan");
    assert_eq!(draft.basis.boot_label, "ANIMA_EFI");
}

#[test]
fn another_installation_is_named_in_the_plan() {
    let mut other = installed("/dev/sdb", "TWO", "ANIMA_EFI");
    other["children"][1]["uuid"] = json!(DATA);
    let draft = plan(Kind::Protect, &facts(other)).expect("a plan");
    assert_eq!(draft.holds, Holds::AnotherInstallation);
    assert!(draft.warnings.contains(&"another-installation"));
}

#[test]
fn a_drive_that_cannot_be_named_or_told_apart_is_refused() {
    refused(Kind::Protect, &facts(blank(" ")), "no-serial");
    refused(Kind::Protect, &facts(blank("ONE")), "same-serial");
    let unknown = draft(Kind::Protect, "0000", &facts(blank("TWO")));
    assert_eq!(
        unknown.err().map(|refusal| refusal.code),
        Some("unknown-drive")
    );
}

#[test]
fn the_drive_of_the_running_system_is_refused() {
    let facts = facts(blank("TWO"));
    let system = drives::drive_id(&facts.disks[0]);
    let refusal = draft(Kind::Protect, &system, &facts).expect_err("a refusal");
    assert_eq!(refusal.code, "system-drive");
}

#[test]
fn a_drive_in_use_is_refused() {
    let with = |part: Value| {
        let mut wanted = blank("TWO");
        wanted["children"] = json!([part]);
        facts(wanted)
    };
    let mounted =
        json!({"path": "/dev/sdb1", "type": "part", "fstype": "ext4", "mountpoints": ["/mnt"]});
    refused(Kind::Protect, &with(mounted), "in-use");
    for kind in ["LVM2_member", "linux_raid_member", "zfs_member"] {
        let part = json!({"path": "/dev/sdb1", "type": "part", "fstype": kind});
        refused(Kind::Protect, &with(part), "pool-member");
    }
    let open = json!({"path": "/dev/sdb1", "type": "part", "children": [
        {"path": "/dev/mapper/x", "type": "crypt"}]});
    refused(Kind::Protect, &with(open), "pool-member");
    let mut volume =
        with(json!({"path": "/dev/sdb1", "type": "part", "fstype": "btrfs", "uuid": DATA}));
    volume.volumes = vec![Volume {
        uuid: DATA.parse().expect("a UUID"),
        model: None,
        serial: None,
    }];
    refused(Kind::Protect, &volume, "data-volume");
}

#[test]
fn a_failing_small_or_removable_drive_is_refused() {
    let mut failing = facts(blank("TWO"));
    failing.wanted = Health::Replace;
    refused(Kind::Protect, &failing, "drive-failing");
    let mut system = facts(blank("TWO"));
    system.in_use = Health::Replace;
    refused(Kind::Protect, &system, "system-drive-failing");
    for (key, value) in [
        ("tran", json!("usb")),
        ("rm", json!(true)),
        ("ro", json!(true)),
        ("size", json!(31 * GIB)),
    ] {
        let mut wanted = blank("TWO");
        wanted[key] = value;
        refused(Kind::Protect, &facts(wanted), "unsuitable-drive");
    }
    let mut small = blank("TWO");
    small["size"] = json!(56 * GIB);
    // The files need 55 GiB with their tenth, and the boot partition is on the drive too.
    refused(Kind::Protect, &facts(small), "too-small");
}

#[test]
fn a_replacement_must_hold_the_partition_of_the_missing_drive() {
    let mut wanted = blank("NEW");
    wanted["size"] = json!(98 * GIB);
    refused(Kind::Replace, &degraded(wanted), "too-small");
    let mut unknown = degraded(blank("NEW"));
    unknown.recorded.clear();
    refused(Kind::Replace, &unknown, "unknown-layout");
}

#[test]
fn each_change_needs_the_right_number_of_drives() {
    refused(Kind::Replace, &facts(blank("TWO")), "one-drive");
    refused(Kind::Protect, &degraded(blank("NEW")), "already-two-drives");
    let mut whole = facts(blank("THREE"));
    whole.filesystem.members.push(member(2, "/dev/sdc2", true));
    refused(Kind::Protect, &whole, "already-two-drives");
    refused(Kind::Replace, &whole, "nothing-missing");
    whole.filesystem.members.push(member(3, "/dev/sdd2", false));
    refused(Kind::Replace, &whole, "unknown-layout");
}

#[test]
fn a_system_without_the_start_rule_or_with_encryption_is_refused() {
    let mut facts = facts(blank("TWO"));
    facts.rule = false;
    refused(Kind::Protect, &facts, "no-start-rule");
    facts.rule = true;
    for start in [Start::Unknown, Start::Stopped] {
        facts.start = start;
        refused(Kind::Protect, &facts, "no-start-rule");
    }
    facts.start = Start::Single;
    let mut drive = running("ANIMA_EFI");
    let mut opened = drive["children"][1].clone();
    opened["path"] = json!("/dev/mapper/system");
    opened["type"] = json!("crypt");
    drive["children"][1] = json!({"path": "/dev/sda2", "type": "part", "partn": 2,
        "fstype": "crypto_LUKS", "children": [opened]});
    facts.disks = listed(vec![drive, blank("TWO")]);
    facts.filesystem.members[0].path = Some("/dev/mapper/system".into());
    refused(Kind::Protect, &facts, "encrypted");
}

#[test]
fn a_plan_ends_after_ten_minutes_and_is_for_one_kind_of_change() {
    let draft = plan(Kind::Protect, &facts(blank("TWO"))).expect("a plan");
    let waiting = token::Waiting::new(Kind::Protect, 1000, draft.basis, draft.system_mib);
    assert!(waiting.valid(Kind::Protect, 1599));
    assert!(!waiting.valid(Kind::Protect, 1600));
    assert!(!waiting.valid(Kind::Replace, 1000));
    let kept = serde_json::to_vec(&waiting).expect("JSON");
    assert_eq!(
        serde_json::from_slice::<token::Waiting>(&kept).expect("a plan"),
        waiting
    );
}

#[test]
fn a_plan_does_not_match_when_the_drive_its_contents_or_the_members_changed() {
    let before = plan(Kind::Protect, &facts(blank("TWO")))
        .expect("a plan")
        .basis;
    let same = plan(Kind::Protect, &facts(blank("TWO")))
        .expect("a plan")
        .basis;
    assert_eq!(same, before);
    let mut larger = blank("TWO");
    larger["size"] = json!(201 * GIB);
    let mut used = blank("TWO");
    used["fstype"] = json!("ext4");
    let mut with_table = blank("TWO");
    with_table["ptuuid"] = json!("new");
    for changed in [larger, used, with_table] {
        assert_ne!(
            plan(Kind::Protect, &facts(changed)).expect("a plan").basis,
            before
        );
    }
    let mut members = facts(blank("TWO"));
    members.filesystem.members[0].devid = 3;
    assert_ne!(plan(Kind::Protect, &members).expect("a plan").basis, before);
}

#[test]
fn an_old_copy_that_is_not_the_chosen_drive_must_be_disconnected() {
    let mut facts = degraded(blank("NEW"));
    let old = installed("/dev/sdc", "TWO", "ANIMA_EFI2");
    facts.disks = listed(vec![running("ANIMA_EFI"), blank("NEW"), old]);
    refused(Kind::Replace, &facts, "old-copy-connected");
    facts.disks.pop();
    assert!(plan(Kind::Replace, &facts).is_ok());
}

#[test]
fn a_repair_from_a_failing_drive_or_over_an_old_copy_warns() {
    for health in [Health::Watch, Health::Replace] {
        let mut facts = degraded(blank("NEW"));
        facts.in_use = health;
        let draft = plan(Kind::Replace, &facts).expect("a plan");
        assert!(draft.warnings.contains(&"system-drive-failing"));
        assert!(!draft.warnings.contains(&"another-drive-is-safer"));
    }
    let old = degraded(installed("/dev/sdb", "TWO", "ANIMA_EFI2"));
    let draft = plan(Kind::Replace, &old).expect("a plan");
    assert!(draft.warnings.contains(&"another-drive-is-safer"));
}
