//! The work of the program: choose places, copy, bring back. Each public method is one command.
mod adopt;
mod browse;
mod config;
mod copying;
mod host;
mod origins;
mod people;
mod places;
mod recovery;
mod restore;
mod running;
mod sources;
mod status;
mod upkeep;

use std::{
    fs::{File, OpenOptions, TryLockError},
    os::unix::fs::OpenOptionsExt as _,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use anima_os_jobs::Folders;
use uuid::Uuid;

use crate::{
    durable,
    failure::{Failure, Reason},
    restic::Engine,
    schedule::Clock,
    state::{AtPlace, State},
    thing::{CopyId, Thing},
};
pub use adopt::AdoptAsk;
use config::Config;
pub use host::{
    FoldersProgram, FoundDrive, Host, Linux, People, Point, Shared, SharedFolder, SharingProgram,
    Space,
};
pub use people::PeopleAsk;
pub use running::{Answered, SameJob};

/// One second in all, because the console waits two for a job to start.
const LOCK_TRIES: u32 = 10;
const LOCK_PAUSE: Duration = Duration::from_millis(100);

/// Where this program keeps its records and finds those of the system.
#[derive(Debug, Clone)]
pub struct Paths {
    /// Survives a restart: the choices, the record, the keys of the server, the cache.
    pub state: PathBuf,
    /// Empty after a restart: mounts, locks and typed keys.
    pub volatile: PathBuf,
    pub jobs: Folders,
    pub hostname: PathBuf,
    pub time_zone: PathBuf,
    /// The record of the people of the shared folders. Its program replaces the whole file, so a
    /// copy of it is always of one moment.
    pub people: PathBuf,
}

impl Default for Paths {
    fn default() -> Self {
        Self {
            state: "/persist/anima-backup".into(),
            volatile: "/run/anima-backup".into(),
            jobs: Folders {
                records: "/persist/anima-jobs".into(),
                volatile: "/run/anima-jobs".into(),
            },
            hostname: "/etc/hostname".into(),
            time_zone: "/persist/anima-time-zone".into(),
            people: "/persist/anima-sharing/people.json".into(),
        }
    }
}

impl Paths {
    #[must_use]
    pub fn cache(&self) -> PathBuf {
        self.state.join("cache")
    }

    fn config(&self) -> PathBuf {
        self.state.join("config.json")
    }

    fn record(&self) -> PathBuf {
        self.state.join("state.json")
    }

    fn unfinished(&self) -> PathBuf {
        self.state.join("unfinished.json")
    }

    fn origins(&self) -> PathBuf {
        self.state.join("origins.json")
    }

    fn copying(&self) -> PathBuf {
        self.volatile.join("copying.json")
    }

    fn restores(&self) -> PathBuf {
        self.state.join("restores")
    }

    /// The random password of this server for one place.
    fn password(&self, place: Uuid) -> PathBuf {
        self.state.join("keys").join(format!("{place}.password"))
    }

    fn typed_keys(&self) -> PathBuf {
        self.volatile.join("keys")
    }

    /// A recovery key that a person typed. It is gone after a restart.
    fn typed_key(&self, place: Uuid) -> PathBuf {
        self.typed_keys().join(format!("{place}.password"))
    }

    fn mount(&self, place: Uuid) -> PathBuf {
        self.volatile.join("place").join(place.to_string())
    }

    fn source(&self) -> PathBuf {
        self.volatile.join("source")
    }
}

/// The backup of this server, with everything that it needs from outside.
#[derive(Clone, Copy)]
pub struct Backup<'a> {
    pub paths: &'a Paths,
    pub engine: &'a Engine,
    pub host: &'a dyn Host,
    pub shared: &'a dyn Shared,
    pub people: &'a dyn People,
    pub clock: &'a dyn Fn() -> Clock,
}

/// One thing to copy or to bring back, and the job identifier that the caller chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunAsk {
    pub thing: Thing,
    pub place: Uuid,
    pub job: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreAsk {
    pub copy: CopyId,
    pub thing: Thing,
    /// A path in the copy, or all of it.
    pub path: Option<String>,
    pub job: Option<Uuid>,
}

impl Backup<'_> {
    fn now(&self) -> i64 {
        (self.clock)().now.timestamp()
    }

    fn config(&self) -> Result<Config, Failure> {
        Config::read(&self.paths.config())
    }

    fn state(&self) -> Result<State, Failure> {
        State::read(&self.paths.record())
    }

    /// Changes what is known of a place. The caller holds the lock.
    fn remember(&self, place: Uuid, change: impl FnOnce(&mut AtPlace)) -> Result<(), Failure> {
        let mut state = self.state()?;
        change(state.places.entry(place).or_default());
        state.write(&self.paths.record())
    }

    /// Only one program at a time copies, restores or changes a place. Reads do not take this.
    fn lock(&self) -> Result<File, Failure> {
        const FAILED: Failure = Failure::internal("The lock of the backup cannot be opened.");
        for folder in [&self.paths.state, &self.paths.volatile, &self.paths.cache()] {
            durable::folder(folder)?;
        }
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(self.paths.volatile.join("lock"))
            .map_err(|_| FAILED)?;
        // Short work, such as a look at a new drive, is no reason to refuse a copy.
        for _ in 0..LOCK_TRIES {
            match lock.try_lock() {
                Ok(()) => return Ok(lock),
                Err(TryLockError::WouldBlock) => thread::sleep(LOCK_PAUSE),
                Err(TryLockError::Error(_)) => return Err(FAILED),
            }
        }
        Err(Reason::Busy.into())
    }

    /// The name of this server in the copies.
    fn server_name(&self) -> String {
        let name = first_line(&self.paths.hostname).unwrap_or_default();
        let plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
        let name: String = name
            .chars()
            .filter(|letter| plain(*letter))
            .take(64)
            .collect();
        let name = name.trim_matches('-');
        if name.is_empty() { "anima" } else { name }.to_owned()
    }
}

fn first_line(file: &Path) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    let line = text.lines().next()?.trim();
    (!line.is_empty()).then(|| line.to_owned())
}
