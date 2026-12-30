//! A place stays on the drive that the person chose.
use std::{
    fs::{self, File},
    os::unix::fs::symlink,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use anima_os_backup::{Drive, DriveId, Engine, Location, Mounts, Reason};

use crate::{
    fake::{COPY, Fake},
    real::wait_until,
};

/// A system disk with two subvolumes, and a folder where a drive can be mounted.
struct Machine {
    fake: Fake,
    mounts: Mounts,
}

impl Machine {
    fn new() -> Self {
        Self::with(&format!(
            r#"echo '{{"message_type":"initialized","id":"{COPY}"}}'; echo '[]'"#
        ))
    }

    fn with(behaviour: &str) -> Self {
        let mut fake = Fake::new(behaviour);
        for folder in ["cache", "usb disk", "by-uuid"] {
            fs::create_dir(fake.path(folder)).unwrap();
        }
        for (device, uuid) in [("sda2", "AAAA"), ("sdb1", "BBBB"), ("sdc1", "CCCC")] {
            File::create(fake.path(device)).unwrap();
            symlink(fake.path(device), fake.path("by-uuid").join(uuid)).unwrap();
        }
        let mounts = Mounts {
            table: fake.path("mountinfo"),
            by_uuid: fake.path("by-uuid"),
        };
        let program = fake.path("restic");
        fake.engine = Engine::with_mounts(program, fake.path("cache"), mounts.clone());
        let machine = Self { fake, mounts };
        machine.plug(None);
        machine
    }

    /// Writes the mount table of the kernel, with `usb` as the source on top of the drive folder.
    fn plug(&self, usb: Option<(&str, &str)>) {
        let root = self.fake.folder.path().canonicalize().unwrap();
        let escaped = |path: PathBuf| path.to_str().unwrap().replace(' ', "\\040");
        let system = root.join("sda2");
        let mut table = format!(
            "21 1 0:20 /@root / ro,relatime shared:1 - btrfs {0} rw\n22 21 0:21 /@persist {1} rw master:2 shared:9 - btrfs {0} rw\n",
            escaped(system),
            escaped(root.join("cache")),
        );
        if let Some((kind, source)) = usb {
            let point = escaped(root.join("usb disk"));
            let source = if kind == "ext4" {
                escaped(root.join(source))
            } else {
                source.into()
            };
            table = format!(
                "{table}40 21 8:17 / {point} rw - autofs systemd-1 rw\n41 21 8:17 / {point} rw,nosuid - {kind} {source} rw\n"
            );
        }
        fs::write(&self.mounts.table, table).unwrap();
    }

    fn place_on(&mut self, drive: DriveId) {
        self.fake.place.location = Location::Folder {
            folder: self.fake.path("usb disk"),
            drive: Drive::Named(drive),
        };
    }
}

#[test]
fn a_place_works_only_on_its_own_drive() {
    let mut machine = Machine::new();
    machine.plug(Some(("ext4", "sdb1")));
    let folder = machine.fake.path("usb disk");
    let drive = machine.fake.engine.drive(&folder).unwrap();
    assert_eq!(drive, DriveId::FileSystem("BBBB".into()));
    assert_eq!(
        machine.fake.engine.drive(&folder.join("new")).unwrap(),
        drive
    );
    machine.place_on(drive);
    machine.fake.repository().create().unwrap();
    assert_eq!(machine.fake.repository().copies(None).unwrap(), []);

    // Unplugged, the empty folder is on the system disk. Then a different drive takes its place.
    for other in [None, Some(("ext4", "sdc1"))] {
        fs::remove_file(machine.fake.path("arguments")).ok();
        machine.plug(other);
        let repository = machine.fake.repository();
        assert_eq!(repository.create().unwrap_err().reason, Reason::TargetAway);
        assert_eq!(
            repository.copies(None).unwrap_err().reason,
            Reason::TargetAway
        );
        assert_eq!(machine.fake.arguments(), "");
    }
}

#[test]
fn a_drive_that_is_pulled_out_ends_the_run_that_waits_for_it() {
    // restic tries again for 15 minutes.
    let mut machine = Machine::with(r#"echo > "$here/started"; while :; do sleep 0.05; done"#);
    machine.plug(Some(("ext4", "sdb1")));
    machine.place_on(DriveId::FileSystem("BBBB".into()));
    let begun = Instant::now();
    let failure = thread::scope(|scope| {
        scope.spawn(|| {
            wait_until("start of restic", || machine.fake.path("started").exists());
            // The mount stays in the table, and its device is gone.
            fs::remove_file(machine.fake.path("sdb1")).unwrap();
        });
        machine.fake.repository().copies(None).unwrap_err()
    });
    assert_eq!(failure.reason, Reason::TargetAway);
    assert!(begun.elapsed() < Duration::from_secs(60));
}

#[test]
fn a_folder_on_the_system_disk_is_no_drive() {
    let machine = Machine::new();
    for folder in ["usb disk", "place"] {
        let failure = machine.fake.engine.drive(&machine.fake.path(folder));
        assert_eq!(failure.unwrap_err().reason, Reason::BadRequest, "{folder}");
    }
}

#[test]
fn a_share_is_known_by_its_address_and_a_nameless_drive_is_refused() {
    let machine = Machine::new();
    let folder = machine.fake.path("usb disk");
    machine.plug(Some(("nfs4", "nas:/copies")));
    let share = machine.fake.engine.drive(&folder).unwrap();
    assert_eq!(share, DriveId::Share("nas:/copies".into()));
    machine.plug(Some(("tmpfs", "tmpfs")));
    assert!(machine.fake.engine.drive(&folder).is_err());
}

#[cfg(target_os = "linux")]
#[test]
fn the_table_of_the_running_system_is_understood() {
    let fake = Fake::new("");
    let failure = fake.engine.drive(&fake.path("place")).unwrap_err();
    assert_eq!(failure.to_string(), "This folder is on the system disk.");
}
