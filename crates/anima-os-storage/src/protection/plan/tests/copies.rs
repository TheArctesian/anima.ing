//! Old copies, pools and what a failed job left on the wanted drive.
use super::*;
use crate::protection::new_drive::Layout;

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
fn a_pool_whose_other_drives_are_absent_is_refused() {
    let mut wanted = blank("TWO");
    wanted["children"] = json!([
        {"path": "/dev/sdb1", "type": "part", "fstype": "btrfs", "label": "photos", "uuid": DATA}]);
    let mut facts = facts(wanted);
    assert!(plan(Kind::Protect, &facts).is_ok());
    facts.expected = Expected::from([("/dev/sdb1".into(), 2)]);
    refused(Kind::Protect, &facts, "pool-member");
    facts.expected.clear();
    refused(Kind::Protect, &facts, "pool-member");
}

#[test]
fn one_of_two_drives_of_another_server_is_refused_with_its_own_words() {
    let mut other = installed("/dev/sdb", "TWO", "ANIMA_EFI");
    other["children"][1]["uuid"] = json!(DATA);
    for mut facts in [facts(other.clone()), degraded(other)] {
        let kind = if facts.start == Start::Single {
            Kind::Protect
        } else {
            Kind::Replace
        };
        assert!(plan(kind, &facts).is_ok());
        facts.expected = Expected::from([("/dev/sdb2".into(), 2)]);
        refused(kind, &facts, "other-server-pair");
    }
}

#[test]
fn what_a_failed_job_left_can_be_erased_again() {
    let layout = Layout {
        table: Uuid::from_u128(1),
        boot: Uuid::from_u128(2),
        system: Uuid::from_u128(3),
        system_mib: 1000,
    };
    let mut left = installed("/dev/sdb", "TWO", "ANIMA_EFI2");
    left["ptuuid"] = json!(layout.table);
    left["children"][0]["partuuid"] = json!(layout.boot);
    left["children"][1]["partuuid"] = json!(layout.system);
    let mut facts = facts(left);
    facts.expected = Expected::from([("/dev/sdb2".into(), 2)]);
    refused(Kind::Protect, &facts, "pool-member");
    facts.unfinished = Some(Change {
        target: Target::of(&facts.disks[1]).expect("a target"),
        layout,
        boot_label: "ANIMA_EFI2".into(),
        replaces: None,
    });
    assert_eq!(plan(Kind::Protect, &facts).err(), None);
}

#[test]
fn an_old_copy_with_other_partitions_warns_of_them() {
    let warned = |old: Value| {
        let draft = plan(Kind::Replace, &degraded(old)).expect("a plan");
        draft.warnings.contains(&"more-than-a-copy")
    };
    let mut old = installed("/dev/sdb", "TWO", "ANIMA_EFI2");
    assert!(!warned(old.clone()));
    let more = json!({"path": "/dev/sdb3", "type": "part", "fstype": "ext4", "uuid": DATA});
    old["children"].as_array_mut().expect("parts").push(more);
    assert!(warned(old));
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
