use super::{
    files::{ENTRY, Plan, Start},
    partition::{Other, among, is_boot},
    proven,
};
use serde_json::json;
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

const NEW: &str = "/nix/store/new-nixos-system-anima-2";
const OLD: &str = "/nix/store/old-nixos-system-anima-1";

#[test]
fn only_a_system_that_worked_is_copied() {
    let state = |phase: &str| json!({"phase": phase, "system": NEW, "previous": OLD});
    assert!(proven(&json!({"phase": "idle"}), OLD));
    assert!(proven(&state("current"), NEW));
    for phase in ["staged", "rolled-back", "withdrawn"] {
        assert!(proven(&state(phase), OLD), "{phase}");
        assert!(!proven(&state(phase), NEW), "{phase}");
    }
    assert!(!proven(&state("booting"), NEW), "a trial");
    assert!(
        !proven(&state("booting"), OLD),
        "a return that is not recorded yet"
    );
    assert!(
        !proven(&state("current"), OLD),
        "a person chose another entry"
    );
}

fn put(path: PathBuf, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn plan(root: &Path) -> Plan {
    put(root.join("system/kernel"), "kernel 2");
    put(root.join("system/initrd"), "initrd 2");
    put(root.join("boot/EFI/BOOT/BOOTX64.EFI"), "loader");
    put(root.join("boot/EFI/systemd/systemd-bootx64.efi"), "loader");
    Plan::new(
        &root.join("boot"),
        Start {
            system: &root.join("system"),
            hash: "new",
            entry: "entry 2".into(),
            menu: "menu".into(),
        },
    )
    .unwrap()
}

fn text(path: PathBuf) -> String {
    fs::read_to_string(path).unwrap()
}

#[test]
fn the_other_partition_starts_the_proven_system_and_no_other() {
    let root = tempfile::tempdir().unwrap();
    let plan = plan(root.path());
    let target = root.path().join("target");
    for (name, body) in [
        ("loader/entries/anima-candidate+2.conf", "a trial"),
        ("loader/entries/nixos-generation-1.conf", "installed"),
        ("loader/entries/anima-current.conf", "entry 1"),
        ("EFI/nixos/kernel.efi", "installed"),
        ("EFI/anima/old/kernel", "kernel 1"),
        ("anima-alone", "100"),
    ] {
        put(target.join(name), body);
    }
    assert!(plan.write(&target).unwrap());
    let entries: Vec<_> = fs::read_dir(target.join("loader/entries"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries, [ENTRY]);
    assert_eq!(text(target.join("loader/entries").join(ENTRY)), "entry 2");
    assert_eq!(text(target.join("EFI/anima/new/kernel")), "kernel 2");
    assert_eq!(text(target.join("EFI/anima/new/initrd")), "initrd 2");
    assert_eq!(text(target.join("EFI/BOOT/BOOTX64.EFI")), "loader");
    assert!(!target.join("EFI/anima/old").exists());
    assert!(!target.join("EFI/nixos").exists());
    assert_eq!(
        text(target.join("anima-alone")),
        "100",
        "the marks are not ours"
    );
    assert!(
        !plan.write(&target).unwrap(),
        "a second copy writes nothing"
    );
}

#[test]
fn a_copy_that_stops_early_keeps_the_old_system_and_gets_no_loader() {
    let root = tempfile::tempdir().unwrap();
    let plan = plan(root.path());
    let target = root.path().join("target");
    put(target.join("loader/entries/anima-current.conf"), "entry 1");
    put(target.join("EFI/anima/old/kernel"), "kernel 1");
    fs::remove_file(root.path().join("system/initrd")).unwrap();
    assert!(plan.write(&target).is_err());
    assert_eq!(text(target.join("loader/entries").join(ENTRY)), "entry 1");
    assert_eq!(text(target.join("EFI/anima/old/kernel")), "kernel 1");
    assert!(!target.join("EFI/BOOT/BOOTX64.EFI").exists());
}

/// `/sys` with drives `a` and `b`; `members` are partitions of the filesystem.
fn sys(root: &Path, count: u8, members: &[&str]) -> PathBuf {
    for name in ["a/a1", "a/a2", "b/b1", "b/b2"] {
        put(root.join("block").join(name).join("partition"), "1");
    }
    let filesystem = root.join("btrfs");
    for id in 1..=count {
        fs::create_dir_all(filesystem.join("devinfo").join(id.to_string())).unwrap();
    }
    fs::create_dir_all(filesystem.join("devices")).unwrap();
    for member in members {
        let name = Path::new(member).file_name().unwrap();
        symlink(
            root.join("block").join(member),
            filesystem.join("devices").join(name),
        )
        .unwrap();
    }
    filesystem
}

#[test]
fn the_copy_goes_to_the_drive_that_does_not_hold_the_boot_partition() {
    let found = |count, members: &[&str], boot: &str| {
        let root = tempfile::tempdir().unwrap();
        let base = fs::canonicalize(root.path()).unwrap();
        let filesystem = sys(&base, count, members);
        among(&filesystem, &base.join("block").join(boot)).map(|other| match other {
            Other::Disk(disk) => disk.file_name().unwrap().to_str().unwrap().to_owned(),
            other => format!("{other:?}"),
        })
    };
    assert_eq!(found(1, &["a/a2"], "a/a1").unwrap(), "None");
    assert_eq!(found(2, &["a/a2", "b/b2"], "a/a1").unwrap(), "b");
    assert_eq!(found(2, &["a/a2", "b/b2"], "b/b1").unwrap(), "a");
    assert_eq!(found(2, &["a/a2"], "a/a1").unwrap(), "Missing");
    assert!(
        found(2, &["a/a2"], "b/b1").is_err(),
        "the boot partition is elsewhere"
    );
    assert!(
        found(3, &["a/a2", "b/b2"], "a/a1").is_err(),
        "a replacement is not done"
    );
}

#[test]
fn only_a_boot_partition_of_this_system_is_written_to() {
    assert!(is_boot("DEVNAME=/dev/b1\nLABEL=ANIMA_EFI2\nTYPE=vfat\n"));
    assert!(is_boot("LABEL=ANIMA_EFI\nTYPE=vfat\n"));
    for tags in [
        "LABEL=EFI\nTYPE=vfat\n",
        "LABEL=ANIMA_OS\nTYPE=btrfs\n",
        "PARTLABEL=ANIMA_EFI\nTYPE=vfat\n",
        "TYPE=vfat\n",
        "",
    ] {
        assert!(!is_boot(tags), "{tags}");
    }
}
