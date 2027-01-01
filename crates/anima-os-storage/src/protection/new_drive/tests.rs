use super::*;
use serde_json::{Value, json};

const TABLE: Uuid = Uuid::from_u128(1);
const BOOT: Uuid = Uuid::from_u128(2);
const SYSTEM: Uuid = Uuid::from_u128(3);

fn layout() -> Layout {
    Layout {
        table: TABLE,
        boot: BOOT,
        system: SYSTEM,
        system_mib: 100,
    }
}

fn old() -> Value {
    json!({"path":"/dev/vdb","type":"disk","size":1000,"model":"M","serial":"S","wwn":"w",
        "ptuuid":"old","children":[
        {"path":"/dev/vdb1","type":"part","partn":1,"partuuid":"p1","size":10,"fstype":"ntfs","uuid":"u1"},
        {"path":"/dev/vdb2","type":"part","partn":2,"partuuid":"p2","size":20,"fstype":"ext4","uuid":"u2"}]})
}

fn disk(value: Value) -> Disk {
    serde_json::from_value(value).expect("a disk")
}

fn state(change: impl Fn(&mut Value)) -> State {
    let target = Target::of(&disk(old())).expect("a target");
    let mut now = old();
    change(&mut now);
    target.state(&layout(), &disk(now))
}

#[test]
fn a_drive_is_the_confirmed_one_only_with_every_part_of_its_identity() {
    assert_eq!(state(|_| {}), State::Before);
    for (key, other) in [
        ("serial", json!("T")),
        ("serial", json!(null)),
        ("model", json!("N")),
        ("wwn", json!("x")),
        ("size", json!(999)),
    ] {
        assert_eq!(
            state(|now| now[key] = other.clone()),
            State::Absent,
            "{key}"
        );
    }
}

#[test]
fn what_a_cut_erase_leaves_is_still_the_confirmed_drive() {
    let wiped = |part: &mut Value| {
        part["fstype"] = json!(null);
        part["uuid"] = json!(null);
    };
    assert_eq!(state(|now| wiped(&mut now["children"][0])), State::Before);
    assert_eq!(state(|now| now["children"] = json!([])), State::Before);
    let blank = |now: &mut Value| {
        now["children"] = json!([]);
        now["ptuuid"] = json!(null);
    };
    assert_eq!(state(blank), State::Before);
    let begun = |now: &mut Value| {
        now["children"] = json!([]);
        now["ptuuid"] = json!(TABLE);
    };
    assert_eq!(state(begun), State::Before);
}

#[test]
fn a_drive_that_somebody_used_in_the_meantime_is_not_written_to() {
    assert_eq!(
        state(|now| now["children"][1]["uuid"] = json!("new")),
        State::Foreign
    );
    assert_eq!(
        state(|now| now["children"][1]["size"] = json!(21)),
        State::Foreign
    );
    assert_eq!(state(|now| now["ptuuid"] = json!("other")), State::Foreign);
    let whole = |now: &mut Value| {
        now["children"] = json!([]);
        now["ptuuid"] = json!(null);
        now["fstype"] = json!("ext4");
    };
    assert_eq!(state(whole), State::Foreign);
}

#[test]
fn the_new_partitions_are_known_by_the_identities_chosen_before() {
    let ours = |now: &mut Value| {
        now["ptuuid"] = json!(TABLE);
        now["children"][0]["partuuid"] = json!(BOOT);
        now["children"][1]["partuuid"] = json!(SYSTEM);
    };
    assert_eq!(state(ours), State::Ours);
    let script = layout().script();
    for id in [TABLE, BOOT, SYSTEM] {
        assert!(script.contains(&id.to_string()));
    }
    let mut now = old();
    ours(&mut now);
    let now = disk(now);
    assert_eq!(
        partition(&now, SYSTEM).expect("a partition").path,
        "/dev/vdb2"
    );
    assert!(partition(&now, TABLE).is_none());
}

#[test]
fn a_prepared_drive_is_filled_again_only_while_it_holds_what_the_job_wrote() {
    let filesystem = Uuid::from_u128(4);
    let change = Change {
        target: Target::of(&disk(old())).expect("a target"),
        layout: layout(),
        boot_label: "ANIMA_EFI2".into(),
        replaces: Some(2),
    };
    let look = |formatted: bool, boot: Value, system: Value, uuid: Value| {
        let now = json!({"path":"/dev/vdb","type":"disk","serial":"S","children":[
            {"path":"/dev/vdb1","type":"part","partuuid":BOOT,"fstype":"vfat","label":boot},
            {"path":"/dev/vdb2","type":"part","partuuid":SYSTEM,"fstype":system,"uuid":uuid}]});
        untouched(&change, &disk(now), filesystem, formatted)
    };
    let label = json!("ANIMA_EFI2");
    assert!(look(true, label.clone(), json!(null), json!(null)));
    assert!(look(true, label.clone(), json!("btrfs"), json!(filesystem)));
    assert!(!look(true, label.clone(), json!("btrfs"), json!(TABLE)));
    assert!(!look(true, label, json!("ext4"), json!(filesystem)));
    assert!(!look(true, json!(null), json!(null), json!(null)));
    assert!(look(false, json!(null), json!(null), json!(null)));
    assert!(!look(false, json!(null), json!("ext4"), json!(null)));
    assert!(!look(true, json!("MINE"), json!(null), json!(null)));
}

#[test]
fn two_drives_that_answer_alike_are_not_told_apart() {
    let disks = [disk(old()), disk(old())];
    let target = Target::of(&disks[0]).expect("a target");
    assert!(target.find(&disks[..1]).is_some());
    assert!(target.find(&disks).is_none());
    let mut nameless = old();
    nameless["serial"] = json!(" ");
    assert!(Target::of(&disk(nameless)).is_none());
}
