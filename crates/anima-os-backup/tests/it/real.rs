//! The real restic with a folder to copy, for the tests that need it.
use std::{
    env,
    ffi::OsString,
    fs::{self, File},
    io::{self, Read as _, Write as _},
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::atomic::AtomicBool,
    thread,
    time::{Duration, Instant},
};

use anima_os_backup::{Copied, CopySource, Failure};

use crate::fake::{Fake, manifest};

/// Waits for another thread or program, but not for ever: a build must end when a test is wrong.
pub fn wait_until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(120), "no {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

pub const MB: u64 = 1024 * 1024;

pub fn needed(variable: &str, test: &str) -> Option<OsString> {
    let value = env::var_os(variable);
    if value.is_none() {
        // Not `eprintln!`: the test harness hides that text of a test that passes.
        let mut terminal = io::stderr();
        writeln!(terminal, "NOT RUN: {test}: {variable} is not set").unwrap();
    }
    value
}

/// The real restic behind the script of the fake, so that its arguments are recorded.
pub struct Real(pub Fake);

impl Real {
    pub fn new(test: &str) -> Option<Self> {
        let program = needed("ANIMA_TEST_RESTIC", test)?;
        let fake = Fake::new(&format!("exec '{}' \"$@\"", program.to_str().unwrap()));
        fs::create_dir(fake.path("source/docs")).unwrap();
        fs::write(fake.path("source/docs/notes[1].txt"), "first").unwrap();
        fs::write(fake.path("source/docs/notes1.txt"), "other").unwrap();
        Some(Self(fake))
    }

    pub fn source(&self, path: &str) -> String {
        self.0.path("source").join(path).to_str().unwrap().into()
    }

    pub fn copy(&self, cancel: &AtomicBool) -> Result<Copied, Failure> {
        let source = CopySource {
            manifest: &manifest("folder:docs"),
            manifest_file: &self.0.path("manifest.json"),
            server: "attic",
            paths: &[self.0.path("source")],
            limit: Duration::from_secs(120),
        };
        let repository = self.0.engine.at(&self.0.place, cancel);
        repository.copy(&source, &mut |_| ())
    }

    pub fn copy_now(&self) -> Copied {
        self.copy(&AtomicBool::new(false)).unwrap()
    }

    /// A copy that a different program runs, slowed to 20 MB each second.
    pub fn slow_copy(&self) -> Child {
        Command::new(env::var_os("ANIMA_TEST_RESTIC").unwrap())
            .args(["backup", "--limit-upload", "20000", "--"])
            .arg(self.0.path("source"))
            .env_clear()
            .env("RESTIC_REPOSITORY", self.0.path("place"))
            .env("RESTIC_PASSWORD_FILE", &self.0.place.password_file)
            .env("RESTIC_CACHE_DIR", self.0.path("cache"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    }

    /// Waits until a running copy has written contents, and so holds its lock.
    pub fn wait_for_contents(&self) {
        let holds_a_file = |folder: io::Result<fs::DirEntry>| {
            let mut files = fs::read_dir(folder.unwrap().path()).unwrap();
            files.next().is_some()
        };
        let contents = self.0.path("place/data");
        wait_until("contents of the copy", || {
            fs::read_dir(&contents).unwrap().any(holds_a_file)
        });
    }

    pub fn locks(&self) -> usize {
        fs::read_dir(self.0.path("place/locks")).unwrap().count()
    }
}

/// Contents that restic cannot make smaller.
pub fn random_file(path: &Path, megabytes: u64) {
    let mut random = File::open("/dev/urandom").unwrap().take(megabytes * MB);
    io::copy(&mut random, &mut File::create(path).unwrap()).unwrap();
}

/// Every entry below `folder`: path, mode, time of change, and contents or target.
pub fn tree(folder: &Path) -> Vec<(PathBuf, u32, i64, Vec<u8>)> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();
            let about = fs::symlink_metadata(&path).unwrap();
            let contents = if about.is_symlink() {
                fs::read_link(&path)
                    .unwrap()
                    .into_os_string()
                    .into_encoded_bytes()
            } else if about.is_dir() {
                folders.push(path.clone());
                Vec::new()
            } else {
                fs::read(&path).unwrap()
            };
            let name = path.strip_prefix(folder).unwrap().to_owned();
            // restic does not set the time of a link on a Mac. It does on Linux.
            let no_time = about.is_symlink() && !cfg!(target_os = "linux");
            let changed = if no_time { 0 } else { about.mtime() };
            found.push((name, about.mode(), changed, contents));
        }
    }
    found.sort();
    found
}
