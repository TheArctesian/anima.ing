//! One server with a shared folder and a source. A source is a folder whose folders are the shares.
use std::{
    cell::{Cell, RefCell},
    fs, io,
    net::SocketAddr,
    os::fd::{AsFd, AsRawFd as _},
    path::{Path, PathBuf},
    time::Duration,
};

use anima_os_bring_over::{
    Error, Result, command,
    drives::Drive,
    engine::{Access, again::Reading},
    host::{Attached, Host, Shelf},
    request::Password,
    server::Login,
    work::{Origin, Setting, run::run},
};
use anima_os_jobs::Folders;
use anima_os_maintenance::Admission;
use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

pub const PASSWORD: &str = "PLANTED-PASSWORD";

pub const NO_NAMES: [String; 0] = [];
pub const NO_FILES: [PathBuf; 0] = [];

/// The name of an open file or folder.
pub fn file_name(open: impl AsFd) -> String {
    let link = format!("/proc/self/fd/{}", open.as_fd().as_raw_fd());
    let path = fs::read_link(link).unwrap();
    path.file_name().unwrap().to_string_lossy().into_owned()
}

type Hook = Box<dyn Fn(usize) -> Result<()>>;

/// The build of the package is not root and may not set the set-group-ID bit.
pub fn own_access() -> Access {
    Access {
        owner: rustix::process::geteuid().as_raw(),
        group: rustix::process::getegid().as_raw(),
        folder_mode: 0o770,
        file_mode: 0o660,
    }
}

pub struct Fake {
    pub root: PathBuf,
    pub free: Cell<Option<u64>>,
    pub removed: Cell<bool>,
    pub addresses: RefCell<Vec<&'static str>>,
    pub launched: RefCell<Vec<Uuid>>,
    pub launch_fails: Cell<bool>,
    pub unclean: Cell<bool>,
    pub true_times: Cell<bool>,
    /// Whether the device of the drive still gives bytes.
    pub answers: Cell<bool>,
    /// The program of the shared folders does not answer.
    pub shelf_fails: Cell<bool>,
    /// It does not answer so many times.
    pub shelf_away_for: Cell<u32>,
    attached: Cell<usize>,
    /// Runs before the source opens for the time that it gets, from 1.
    pub on_attach: RefCell<Hook>,
    placed: Cell<usize>,
    /// Runs at each short step.
    pub on_short_step: RefCell<Hook>,
}

impl Fake {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.into(),
            free: Cell::new(Some(1 << 30)),
            removed: Cell::new(false),
            addresses: RefCell::new(vec!["192.168.1.9:445"]),
            launched: RefCell::default(),
            launch_fails: Cell::new(false),
            unclean: Cell::new(false),
            true_times: Cell::new(true),
            answers: Cell::new(true),
            shelf_fails: Cell::new(false),
            shelf_away_for: Cell::new(0),
            attached: Cell::new(0),
            on_attach: RefCell::new(Box::new(|_| Ok(()))),
            placed: Cell::new(0),
            on_short_step: RefCell::new(Box::new(|_| Ok(()))),
        }
    }
}

fn count(cell: &Cell<usize>) -> usize {
    cell.set(cell.get() + 1);
    cell.get()
}

impl Host for Fake {
    fn drives(&self) -> Result<Vec<Drive>> {
        Ok(vec![Drive {
            id: Some("AA-BB".into()),
            name: "Blue stick".into(),
            filesystem: Some("ext4".into()),
            bytes: 64,
            model: None,
            usable: true,
            reason: None,
            device: "/dev/none".into(),
        }])
    }

    fn resolve(&self, _: &str) -> io::Result<Vec<SocketAddr>> {
        let found = self.addresses.borrow();
        Ok(found.iter().map(|text| text.parse().unwrap()).collect())
    }

    fn shares(&self, login: Login<'_>) -> Result<Vec<String>> {
        assert_eq!(login.address.to_string(), "192.168.1.9:445");
        Ok(vec!["films".into(), "photos".into()])
    }

    fn attach(&self, from: &Origin, password: Option<&Password>, share: &str) -> Result<Attached> {
        (self.on_attach.borrow())(count(&self.attached))?;
        // `Password` shows nothing, so its words come from the record of the job in `secrets`.
        if matches!(from, Origin::Server { .. }) && password.is_none() {
            return Err(Error::SignInRefused);
        }
        let folder = fs::File::open(self.root.join("source").join(share));
        folder
            .map(|open| Attached {
                top: open.into(),
                unclean: self.unclean.get(),
                true_times: self.true_times.get(),
                device: matches!(from, Origin::Drive { .. }).then(|| "/dev/none".into()),
            })
            .map_err(|_| Error::NotFound("The server has no such share."))
    }

    fn answers(&self, _: &str) -> bool {
        self.answers.get()
    }

    fn shelf(&self, folder: Uuid) -> Result<Shelf> {
        let away = self.shelf_away_for.get();
        self.shelf_away_for.set(away.saturating_sub(1));
        if away > 0 || self.shelf_fails.get() {
            return Err(Error::FoldersUnavailable);
        }
        if folder != FOLDER {
            return Err(Error::FolderGone);
        }
        Ok(Shelf {
            name: "Family".into(),
            path: self.root.join("shared"),
            free: self.free.get(),
            removed: self.removed.get(),
        })
    }

    fn shelves(&self) -> Result<Vec<PathBuf>> {
        // The first one is erased, and still in the list.
        Ok(vec![self.root.join("erased"), self.root.join("shared")])
    }

    fn launch(&self, job: Uuid) -> Result<()> {
        if self.launch_fails.get() {
            return Err(Error::Failed("The copy could not be started."));
        }
        self.launched.borrow_mut().push(job);
        Ok(())
    }

    fn short_step(&self) -> Result<Option<Admission>> {
        (self.on_short_step.borrow())(count(&self.placed))?;
        Ok(None)
    }
}

pub const FOLDER: Uuid = Uuid::from_u128(0x0199_a0b1_1111_7aaa_8bbb_0000_0000_0001);

pub struct World {
    pub host: Fake,
    pub reading: Reading,
    _root: Option<TempDir>,
}

impl World {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for folder in [
            "source",
            "shared",
            "state",
            "run",
            "persist-jobs",
            "run-jobs",
        ] {
            fs::create_dir(root.path().join(folder)).unwrap();
        }
        Self {
            host: Fake::new(root.path()),
            reading: Reading::SYSTEM,
            _root: Some(root),
        }
    }

    /// The same server for another program.
    pub fn again(root: &Path) -> Self {
        Self {
            host: Fake::new(root),
            reading: Reading::SYSTEM,
            _root: None,
        }
    }

    pub fn path(&self, path: &str) -> PathBuf {
        self.host.root.join(path)
    }

    pub fn write(&self, path: &str, text: impl AsRef<[u8]>) {
        let path = self.path(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.path(path)).unwrap()
    }

    pub fn setting(&self) -> Setting<'_> {
        Setting {
            host: &self.host,
            state: self.path("state"),
            volatile: self.path("run"),
            jobs: Folders {
                records: self.path("persist-jobs"),
                volatile: self.path("run-jobs"),
            },
            access: own_access(),
            reading: self.reading,
            wait: Duration::from_millis(1),
        }
    }

    pub fn ask(&self, words: &str, input: &Value) -> Result<Value> {
        command::act(&self.setting(), &[words], input.to_string().as_bytes())
    }

    pub fn start(&self, picks: &[&str]) -> Uuid {
        self.start_with(&request(picks))
    }

    pub fn start_with(&self, request: &Value) -> Uuid {
        let answer = self.ask("start", request).unwrap();
        answer["job"].as_str().unwrap().parse().unwrap()
    }

    /// What the unit does.
    pub fn run(&self, job: Uuid) {
        run(&self.setting(), job).unwrap();
    }

    /// A job whose check a person sees now.
    pub fn ready(&self, picks: &[&str]) -> Uuid {
        let job = self.start(picks);
        self.run(job);
        assert_eq!(self.state(job), "ready", "{}", self.job(job));
        job
    }

    pub fn change(&self, words: &str, job: Uuid) -> Result<Value> {
        self.ask(words, &json!({ "job": job }))
    }

    /// A job that a person approved and whose unit did not run yet.
    pub fn approved(&self, picks: &[&str]) -> Uuid {
        let job = self.ready(picks);
        self.change("approve", job).unwrap();
        job
    }

    pub fn job(&self, job: Uuid) -> Value {
        let status = self.ask("status", &json!({})).unwrap();
        let jobs = status["jobs"].as_array().unwrap();
        let found = jobs.iter().find(|found| found["id"] == json!(job));
        found.cloned().unwrap_or(Value::Null)
    }

    pub fn state(&self, job: Uuid) -> String {
        self.job(job)["state"].as_str().unwrap_or("none").into()
    }

    pub fn error(&self, job: Uuid) -> String {
        let job = self.job(job);
        job["error"]["code"].as_str().unwrap_or("none").into()
    }

    pub fn on_attach(&self, hook: impl Fn(usize) -> Result<()> + 'static) {
        self.host.attached.set(0);
        *self.host.on_attach.borrow_mut() = Box::new(hook);
    }

    /// The names in the shared folder, with the private folder if there is one.
    pub fn shared(&self) -> Vec<String> {
        let entries = fs::read_dir(self.path("shared")).unwrap();
        let name = |entry: io::Result<fs::DirEntry>| entry.unwrap().file_name().into_string();
        let mut names: Vec<_> = entries.map(|entry| name(entry).unwrap()).collect();
        names.sort();
        names
    }

    /// The files of the program in which `text` is.
    pub fn holds(&self, text: &str) -> Vec<PathBuf> {
        let folders = ["state", "run", "persist-jobs", "run-jobs", "shared"];
        let mut waiting: Vec<_> = folders.iter().map(|folder| self.path(folder)).collect();
        let mut found = Vec::new();
        while let Some(path) = waiting.pop() {
            if path.is_dir() {
                waiting.extend(
                    fs::read_dir(path)
                        .unwrap()
                        .map(|entry| entry.unwrap().path()),
                );
            } else if String::from_utf8_lossy(&fs::read(&path).unwrap()).contains(text) {
                found.push(path);
            }
        }
        found
    }
}

/// The same choice from the drive.
pub fn drive_request(picks: &[&str]) -> Value {
    let mut request = request(picks);
    request["source"] = json!({ "kind": "drive", "id": "AA-BB" });
    request
}

pub fn request(picks: &[&str]) -> Value {
    let picks: Vec<_> = picks.iter().map(|path| json!({ "path": path })).collect();
    json!({ "requestId": Uuid::now_v7(), "folder": FOLDER, "items": picks,
        "source": { "kind": "server", "address": "nas.local", "name": "ann", "password": PASSWORD } })
}
