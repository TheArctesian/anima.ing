use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
};

use anima_os_backup::{
    Clock, Engine, Failure, Mounts,
    answer::{Copies, Health, Runs},
    work::{Answered, Backup, FoundDrive, Paths, RunAsk, Shared as _, SharedFolder},
};
use chrono::{DateTime, NaiveTime, TimeDelta, Utc};
use serde_json::Value;
use tempfile::TempDir;
use uuid::Uuid;

use crate::real::{needed, tree};

mod outside;

pub const BLUE: &str = "3f1c9a52-0b7e-4a55-9d0c-6e2f1b8a7d43";
pub const GIB: u64 = 1024 * 1024 * 1024;
/// Far from the nightly turn at 03:00.
const NOON: NaiveTime = NaiveTime::from_hms_opt(12, 0, 0).unwrap();
/// Why a call of the program ended without a result.
pub const POWER_LOST: &str = "the power is lost";

/// One server, with its drives and folders.
pub struct World {
    pub root: PathBuf,
    pub paths: Paths,
    engine: Engine,
    now: Mutex<DateTime<Utc>>,
    pub free: AtomicU64,
    /// Every drive that the server lists, plugged in or not.
    drives: Mutex<Vec<FoundDrive>>,
    pub mounts: AtomicUsize,
    folders: Mutex<Vec<SharedFolder>>,
    /// What the program that shares folders was asked, and what it answers.
    pub asked: Mutex<Vec<Value>>,
    pub answer: Mutex<Value>,
    pub nested: AtomicBool,
    /// No point and no folder can be removed.
    pub stuck: AtomicBool,
    pub clock_set: AtomicBool,
    /// The server loses its power at this step, counted from now. Zero is never.
    pub power_lost_in: AtomicU64,
    /// A person moves a folder to Removed at this step.
    pub removed_in: AtomicU64,
    _folder: TempDir,
}

impl World {
    /// `None` when the real restic is not there. `behaviour` is shell text that runs before
    /// it, and can start it itself as `$restic`.
    pub fn new(test: &str, behaviour: &str) -> Option<Self> {
        let restic = needed("ANIMA_TEST_RESTIC", test)?;
        Some(Self::with_program(Path::new(&restic), behaviour))
    }

    pub fn with_program(restic: &Path, behaviour: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        for name in [
            "persist/jobs",
            "persist/anima-sharing",
            "run/jobs",
            "drives",
            "by-uuid",
            "dev",
            "folders",
            "bin",
        ] {
            fs::create_dir_all(root.join(name)).unwrap();
        }
        let program = root.join("bin/restic");
        symlink(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/it/fake-restic.sh"),
            &program,
        )
        .unwrap();
        let script = format!(
            "restic='{}'\n{behaviour}\nexec \"$restic\" \"$@\"\n",
            restic.to_str().unwrap()
        );
        fs::write(root.join("bin/behaviour"), script).unwrap();
        fs::write(root.join("persist/hostname"), "attic\n").unwrap();
        fs::write(root.join("persist/time-zone"), "Europe/Amsterdam\n").unwrap();
        let paths = paths(&root);
        let mounts = Mounts {
            table: root.join("mountinfo"),
            by_uuid: root.join("by-uuid"),
        };
        let world = Self {
            engine: Engine::with_mounts(program, paths.cache(), mounts),
            paths,
            // The nightly turn is at 03:00, so a test must not depend on the hour when it runs.
            now: Mutex::new(Utc::now().date_naive().and_time(NOON).and_utc()),
            free: AtomicU64::new(100 * GIB),
            drives: Mutex::default(),
            mounts: AtomicUsize::new(0),
            folders: Mutex::default(),
            asked: Mutex::default(),
            answer: Mutex::default(),
            nested: AtomicBool::new(false),
            stuck: AtomicBool::new(false),
            clock_set: AtomicBool::new(true),
            power_lost_in: AtomicU64::new(0),
            removed_in: AtomicU64::new(0),
            root,
            _folder: folder,
        };
        world.new_drive(BLUE);
        world.plug(BLUE);
        world.later(TimeDelta::zero());
        world
    }

    pub fn new_drive(&self, file_system: &str) {
        fs::create_dir(self.drive(file_system)).unwrap();
        self.drives.lock().unwrap().push(FoundDrive {
            file_system: Some(file_system.into()),
            model: Some("Stick".into()),
            label: None,
            format: Some("ext4".into()),
            size_bytes: 200 * GIB,
            in_use: false,
        });
    }

    pub fn change_drive(&self, change: impl FnOnce(&mut FoundDrive)) {
        change(&mut self.drives.lock().unwrap()[0]);
    }

    pub fn drive(&self, file_system: &str) -> PathBuf {
        self.root.join("drives").join(file_system)
    }

    pub fn plug(&self, file_system: &str) {
        let device = self.root.join("dev").join(file_system);
        fs::write(&device, "").unwrap();
        symlink(device, self.root.join("by-uuid").join(file_system)).unwrap();
        self.write_mounts(|file_system| self.root.join("dev").join(file_system));
    }

    /// The drive says that it is the disk with the system.
    pub fn plug_the_system_disk(&self) {
        self.write_mounts(|_| "/dev/system".into());
    }

    fn write_mounts(&self, source: impl Fn(&str) -> PathBuf) {
        let mut table = "1 0 8:1 / / rw - ext4 /dev/system rw\n".to_owned();
        for link in fs::read_dir(self.root.join("by-uuid")).unwrap() {
            let name = link.unwrap().file_name().into_string().unwrap();
            let (point, source) = (self.drive(&name), source(&name));
            let line = format!(
                "2 1 8:2 / {} rw - ext4 {} rw\n",
                point.display(),
                source.display()
            );
            table.push_str(&line);
        }
        fs::write(self.root.join("mountinfo"), table).unwrap();
    }

    /// Pulls the drive out: its contents are gone at once, also below an open mount.
    pub fn unplug(&self, file_system: &str) {
        fs::remove_file(self.root.join("by-uuid").join(file_system)).unwrap();
        fs::rename(self.drive(file_system), self.root.join("pulled")).unwrap();
    }

    pub fn plug_again(&self, file_system: &str) {
        fs::rename(self.root.join("pulled"), self.drive(file_system)).unwrap();
        self.plug(file_system);
    }

    /// The drive of another server is now in this one.
    pub fn take_drive(&self, from: &Self) {
        let _ = fs::remove_dir_all(self.drive(BLUE));
        fs::rename(from.drive(BLUE), self.drive(BLUE)).unwrap();
    }

    /// A shared folder with these files.
    pub fn folder(&self, name: &str, files: &[(&str, &str)]) -> SharedFolder {
        let made = self.create(name, GIB).unwrap();
        for (file, text) in files {
            let path = made.path.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        made
    }

    pub fn now(&self) -> DateTime<Utc> {
        *self.now.lock().unwrap()
    }

    pub fn later(&self, time: TimeDelta) {
        *self.now.lock().unwrap() += time;
        fs::write(self.root.join("bin/now"), self.now().to_rfc3339()).unwrap();
    }

    pub fn with<T>(&self, work: impl FnOnce(Backup<'_>) -> T) -> T {
        let clock = || {
            self.step();
            // A real clock goes on while the work runs.
            self.later(TimeDelta::seconds(1));
            Clock {
                now: self.now(),
                set: self.clock_set.load(Ordering::Relaxed),
            }
        };
        work(Backup {
            paths: &self.paths,
            engine: &self.engine,
            host: self,
            shared: self,
            people: self,
            clock: &clock,
        })
    }

    /// A place with a checked recovery key, which is returned too.
    pub fn ready_place(&self) -> (Uuid, String) {
        self.ready_place_on(BLUE)
    }

    pub fn ready_place_on(&self, file_system: &str) -> (Uuid, String) {
        self.with(|backup| {
            let id = backup
                .add_place(file_system, "Blue drive")
                .unwrap()
                .place
                .id;
            let key = backup.create_key(id).unwrap().recovery_key;
            backup.check_key(id, &key).unwrap();
            (id, key)
        })
    }

    pub fn run(&self, thing: &str, place: Uuid) -> Result<Runs, Failure> {
        let ask = RunAsk {
            thing: thing.parse().unwrap(),
            place,
            job: None,
        };
        match self.with(|backup| backup.run(&ask))? {
            Answered::Done(runs) => Ok(runs),
            Answered::Same(same) => panic!("{same:?}"),
        }
    }

    /// Whether a recovery key opens the copies on the drive.
    pub fn opens(&self, key: &str) -> bool {
        let file = self.root.join("tried-key");
        fs::write(&file, key).unwrap();
        let ended = Command::new(std::env::var_os("ANIMA_TEST_RESTIC").unwrap())
            .args(["--no-cache", "--no-lock", "cat", "config"])
            .env("RESTIC_REPOSITORY", super::locks::store(self))
            .env("RESTIC_PASSWORD_FILE", file)
            .output();
        ended.unwrap().status.success()
    }

    pub fn copies(&self) -> Copies {
        self.with(|backup| backup.copies(None, false)).unwrap()
    }

    pub fn state(&self) -> Health {
        self.with(|backup| backup.status()).unwrap().state
    }

    /// The restore points of every folder.
    pub fn points(&self) -> usize {
        let folders = self.folders.lock().unwrap();
        let points = folders
            .iter()
            .map(|folder| folder.path.with_file_name("points"));
        points
            .filter_map(|points| fs::read_dir(points).ok())
            .flatten()
            .count()
    }

    pub fn folder_names(&self) -> Vec<String> {
        let folders = self.folders.lock().unwrap();
        folders.iter().map(|folder| folder.name.clone()).collect()
    }

    /// Whether a file of the server holds this text.
    pub fn holds(&self, folder: &str, text: &str) -> bool {
        let has = |file: &(PathBuf, u32, i64, Vec<u8>)| {
            let mut parts = file.3.windows(text.len());
            parts.any(|part| part == text.as_bytes())
        };
        tree(&self.root.join(folder)).iter().any(has)
    }

    pub fn arguments(&self) -> String {
        fs::read_to_string(self.root.join("bin/arguments")).unwrap_or_default()
    }
}

fn paths(root: &Path) -> Paths {
    Paths {
        state: root.join("persist/backup"),
        volatile: root.join("run/backup"),
        jobs: anima_os_jobs::Folders {
            records: root.join("persist/jobs"),
            volatile: root.join("run/jobs"),
        },
        hostname: root.join("persist/hostname"),
        time_zone: root.join("persist/time-zone"),
        people: root.join("persist/anima-sharing/people.json"),
    }
}
