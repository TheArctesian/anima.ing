mod compatibility;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt as _, process::Command};

fn inventory(disks: &[Value]) -> std::process::Output {
    inventory_with(disks, "exit 1")
}

/// `pvs` is a shell body that stands in for the LVM listing of the live system.
fn inventory_with(disks: &[Value], pvs: &str) -> std::process::Output {
    let directory = tempfile::tempdir().expect("fixture directory");
    let script = directory.path().join("lsblk");
    let path = std::env::var("PATH").expect("executable search path");
    let shell = std::env::split_paths(&path)
        .map(|dir| dir.join("sh"))
        .find(|file| file.is_file())
        .expect("POSIX shell");
    let data = serde_json::to_string(&json!({"blockdevices": disks})).expect("inventory JSON");
    fs::write(
        &script,
        format!(
            "#!{}\ncat <<'INVENTORY'\n{data}\nINVENTORY\n",
            shell.display()
        ),
    )
    .expect("fixture executable");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).expect("fixture permissions");
    let listing = directory.path().join("pvs");
    fs::write(&listing, format!("#!{}\n{pvs}\n", shell.display())).expect("fixture executable");
    fs::set_permissions(&listing, fs::Permissions::from_mode(0o700)).expect("fixture permissions");
    Command::new(env!("CARGO_BIN_EXE_anima-os-install"))
        .arg("inventory")
        .env("PATH", format!("{}:{path}", directory.path().display()))
        .output()
        .expect("native inventory")
}

#[test]
fn eligibility_excludes_every_live_or_removable_dependency() {
    let disk = json!({"path":"/dev/synthetic", "type":"disk", "size":68_719_476_736_u64,
        "maj:min":"254:0", "ro":false, "rm":false, "mountpoints":[null]});
    let mut disks = vec![disk.clone()];
    for (key, value) in [
        ("ro", json!(true)),
        ("rm", json!(true)),
        ("tran", json!("usb")),
        ("size", json!(1024)),
        ("mountpoints", json!(["/mounted"])),
        (
            "children",
            json!([{"path":"/dev/synthetic1", "type":"part", "mountpoints":["/mounted"]}]),
        ),
        (
            "children",
            json!([{"path":"/dev/mapper/synthetic", "type":"crypt"}]),
        ),
    ] {
        let mut excluded = disk.clone();
        excluded[key] = value;
        disks.push(excluded);
    }
    let result = inventory(&disks);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    let values: Vec<Value> = serde_json::from_slice(&result.stdout).expect("inventory response");
    assert_eq!(values[0]["eligible"], true);
    assert!(values[1..].iter().all(|disk| disk["eligible"] == false));
}

#[test]
fn flat_partition_inventory_fails_closed() {
    let result = inventory(&[json!({"path":"/dev/synthetic1", "type":"part"})]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("dependency tree"));
}

fn disk(path: &str, number: &str, children: &Value) -> Value {
    json!({"path":path, "type":"disk", "size":68_719_476_736_u64, "maj:min":number,
        "ro":false, "rm":false, "mountpoints":[null], "children":children})
}

fn verdicts(result: &std::process::Output) -> Vec<Value> {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    serde_json::from_slice(&result.stdout).expect("inventory response")
}

fn volume(path: &str) -> Value {
    json!({"path":path, "type":"lvm", "mountpoints":[null]})
}

fn partition(path: &str, children: &Value) -> Value {
    json!({"path":path, "type":"part", "mountpoints":[null], "children":children})
}

#[test]
fn os3_r17_old_lvm_only_on_the_disk_is_selectable_after_confirmation() {
    let disks = [disk(
        "/dev/sda",
        "8:0",
        &json!([partition(
            "/dev/sda1",
            &json!([volume("/dev/mapper/vg0-root")])
        )]),
    )];
    let values = verdicts(&inventory_with(&disks, "echo '  vg0|/dev/sda1'"));
    assert_eq!(values[0]["eligible"], true);
    assert_eq!(values[0]["release"], true);
    assert!(
        values[0]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("LVM") && reason.contains("erased"))
    );
}

#[test]
fn os3_r17_inactive_member_of_an_active_group_also_requires_confirmation() {
    let disks = [
        disk(
            "/dev/sda",
            "8:0",
            &json!([partition(
                "/dev/sda1",
                &json!([volume("/dev/mapper/vg0-root")])
            )]),
        ),
        disk(
            "/dev/sdb",
            "8:16",
            &json!([partition("/dev/sdb1", &json!([]))]),
        ),
    ];
    let values = verdicts(&inventory_with(
        &disks,
        "printf '  vg0|/dev/sda1\\n  vg0|/dev/sdb1\\n'",
    ));
    for value in values {
        assert_eq!(value["eligible"], true);
        assert_eq!(value["release"], true);
        assert_eq!(value["linked"], json!(["/dev/sda", "/dev/sdb"]));
    }
}

#[test]
fn os3_r17_raid_array_on_two_disks_requires_both() {
    let array = json!({"path":"/dev/md0", "type":"raid1", "mountpoints":[null]});
    let disks = [
        disk(
            "/dev/sda",
            "8:0",
            &json!([partition("/dev/sda1", &json!([array.clone()]))]),
        ),
        disk(
            "/dev/sdb",
            "8:16",
            &json!([partition("/dev/sdb1", &json!([array]))]),
        ),
    ];
    let values = verdicts(&inventory(&disks));
    for value in &values {
        assert_eq!(value["eligible"], true);
        assert_eq!(value["release"], true);
        assert_eq!(value["linked"], json!(["/dev/sda", "/dev/sdb"]));
    }
    assert!(values.iter().all(|disk| disk["reason"].is_string()));
}

#[test]
fn os3_r17_raid_array_only_on_the_disk_needs_release() {
    let array = json!({"path":"/dev/md0", "type":"raid1", "mountpoints":[null]});
    let values = verdicts(&inventory(&[disk(
        "/dev/sda",
        "8:0",
        &json!([partition("/dev/sda1", &json!([array]))]),
    )]));
    assert_eq!(values[0]["eligible"], true);
    assert_eq!(values[0]["release"], true);
}

#[test]
fn os3_r17_mounted_volume_or_unreadable_lvm_is_excluded_with_a_reason() {
    let mounted = json!({"path":"/dev/mapper/vg0-root", "type":"lvm", "mountpoints":["/"]});
    let values = verdicts(&inventory(&[
        disk(
            "/dev/sda",
            "8:0",
            &json!([partition("/dev/sda1", &json!([mounted]))]),
        ),
        disk(
            "/dev/sdb",
            "8:16",
            &json!([partition(
                "/dev/sdb1",
                &json!([volume("/dev/mapper/vg1-data")])
            )]),
        ),
    ]));
    // `inventory` stands in a `pvs` that fails, so the second disk cannot be checked.
    for value in &values {
        assert_eq!(value["eligible"], false);
        assert!(value["reason"].is_string());
    }
}

#[test]
fn os3_r17_unmounted_installer_medium_is_excluded_by_its_label() {
    let medium =
        json!({"path":"/dev/sdc1", "type":"part", "label":"ANIMA_INSTALL", "mountpoints":[null]});
    let values = verdicts(&inventory(&[disk("/dev/sdc", "8:32", &json!([medium]))]));
    assert_eq!(values[0]["eligible"], false);
    assert!(
        values[0]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("installation medium"))
    );
}

fn alma_disks() -> Vec<Value> {
    [
        ("/dev/sda", "8:0", "2"),
        ("/dev/sdb", "8:16", "1"),
        ("/dev/nvme0n1", "259:0", "p2"),
    ]
    .map(|(path, num, part)| {
        let mut pv = partition(
            &format!("{path}{part}"),
            &json!([volume("/dev/mapper/almalinux-root")]),
        );
        pv["fstype"] = json!("LVM2_member");
        disk(path, num, &json!([pv]))
    })
    .to_vec()
}

const ALMA: &str = "printf '  A-b|/dev/sda2\n  A-b|/dev/sdb1\n  A-b|/dev/nvme0n1p2\n'";

#[test]
fn alma_root_across_three_disks_links_only_its_members() {
    let mut devices = alma_disks();
    devices.push(disk("/dev/sdd", "8:48", &json!([])));
    let values = verdicts(&inventory_with(&devices, ALMA));
    for d in &values[..3] {
        assert_eq!(d["linked"], json!(["/dev/nvme0n1", "/dev/sda", "/dev/sdb"]));
        assert_eq!(d["eligible"], true);
        assert_eq!(d["release"], true);
    }
    assert_eq!(values[3]["release"], false);
    assert!(values[3].get("linked").is_none());
}

#[test]
fn unsafe_member_blocks_the_whole_set() {
    for (key, value) in [
        ("ro", json!(true)),
        ("rm", json!(true)),
        ("tran", json!("usb")),
        ("label", json!("ANIMA_INSTALL")),
        ("mountpoints", json!(["/iso"])),
    ] {
        let mut devices = alma_disks();
        devices[1][key] = value;
        let values = verdicts(&inventory_with(&devices, ALMA));
        assert!(values.iter().all(|d| d["eligible"] == false), "{key}");
    }
    let values = verdicts(&inventory_with(&alma_disks()[..2], ALMA));
    assert!(values.iter().all(|d| d["eligible"] == false));
}
