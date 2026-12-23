//! The inventory consumed by the graphical installer must separate what it
//! recognizes from which drives it requires the operator to erase together.
use super::{ALMA, alma_disks, disk, inventory, inventory_with, partition, verdicts, volume};
use serde_json::{Value, json};

fn detects(device: &Value, expected: &str) {
    let hints = device["detected"].as_array().expect("storage hints");
    assert!(
        hints
            .iter()
            .filter_map(Value::as_str)
            .any(|hint| hint.contains(expected)),
        "missing {expected} in {hints:?}"
    );
}

#[test]
fn windows_recovery_and_locked_bitlocker_are_one_reviewed_drive() {
    let windows = disk(
        "/dev/sda",
        "8:0",
        &json!([
            {"path":"/dev/sda1","type":"part","fstype":"BitLocker","partlabel":"Windows"},
            {"path":"/dev/sda2","type":"part","fstype":"ntfs","label":"Recovery"}
        ]),
    );
    let values = verdicts(&inventory(&[windows]));
    let device = &values[0];
    for hint in ["Windows", "NTFS", "BitLocker"] {
        detects(device, hint);
    }
    assert_eq!(device["eligible"], true);
    assert_eq!(device["release"], true);
    assert!(device.get("linked").is_none());
}

#[test]
fn distinct_linux_volume_groups_keep_independent_erase_choices() {
    let mut disks = alma_disks();
    for (path, number, mapper) in [
        ("/dev/sdc", "8:32", "/dev/mapper/ubuntu--vg-ubuntu--lv"),
        ("/dev/sdd", "8:48", "/dev/mapper/pve-root"),
    ] {
        let mut pv = partition(&format!("{path}3"), &json!([volume(mapper)]));
        pv["fstype"] = json!("LVM2_member");
        disks.push(disk(path, number, &json!([pv])));
    }
    let listing = format!("{ALMA}\nprintf 'other-1|/dev/sdc3\\nother-2|/dev/sdd3\\n'");
    let values = verdicts(&inventory_with(&disks, &listing));
    detects(&values[0], "AlmaLinux");
    for (device, system) in [(&values[3], "Ubuntu"), (&values[4], "Proxmox")] {
        detects(device, system);
        detects(device, "LVM");
        assert_eq!(device["eligible"], true);
        assert_eq!(device["release"], true);
        assert!(device.get("linked").is_none());
    }
}

#[test]
fn pool_identity_links_members_even_when_an_unrelated_disk_has_the_same_label() {
    for (kind, label, shared, other) in [
        (
            "btrfs",
            "Fedora",
            "e95d705f-74b7-4b88-b02c-9543a771f2a1",
            "85aad254-50d8-4bdb-9803-74f72bf4c3d7",
        ),
        (
            "zfs_member",
            "TrueNAS",
            "11635768420256954630",
            "6175295360818407823",
        ),
    ] {
        let mut disks = [
            ("/dev/sda", "8:0", shared),
            ("/dev/sdb", "8:16", shared),
            ("/dev/sdc", "8:32", other),
        ]
        .map(|(path, number, uuid)| {
            disk(
                path,
                number,
                &json!([{
                    "path":format!("{path}1"),"type":"part","fstype":kind,"uuid":uuid,"label":label
                }]),
            )
        });
        let values = verdicts(&inventory(&disks));
        // The disk tree is synthetic, but the kernel is real. Hosts with
        // ZFS support cannot prove that the fixture pool is not imported.
        let available = kind != "zfs_member"
            || ["/sys/module/zfs", "/proc/spl/kstat/zfs", "/dev/zfs"]
                .iter()
                .all(|path| matches!(std::path::Path::new(path).try_exists(), Ok(false)));
        for device in &values[..2] {
            detects(device, label);
            assert_eq!(device["linked"], json!(["/dev/sda", "/dev/sdb"]));
            assert_eq!(device["eligible"], available);
            assert_eq!(device["release"], available);
        }
        assert!(values[2].get("linked").is_none());
        if kind == "zfs_member" {
            assert_eq!(values[2]["release"], available);
        }
        disks[1]["tran"] = json!("usb");
        let protected = verdicts(&inventory(&disks));
        assert_eq!(protected[0]["eligible"], false);
        assert_eq!(protected[2]["eligible"], available);
    }
}
