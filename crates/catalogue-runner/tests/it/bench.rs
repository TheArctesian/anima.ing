//! A machine for a test: the stand-in for the engine and an application that answers.

use std::{
    fs,
    io::{Read as _, Write as _},
    net::TcpListener,
    os::unix::fs::PermissionsExt as _,
    path::PathBuf,
    thread,
    time::Duration,
};

use anima_applications::settings::Machine;
use catalogue::Recipe;
use catalogue_runner::{
    engine::Engine,
    report::Report,
    stop::Stop,
    trial::{self, Bench},
};
use tempfile::TempDir;

pub struct Place {
    folder: TempDir,
}

impl Place {
    /// `service` is the one service of the recipe under test.
    pub fn new(service: &str) -> Self {
        let place = Self {
            folder: tempfile::tempdir().expect("a folder"),
        };
        for name in ["state", "work", "groups"] {
            fs::create_dir(place.path(name)).expect("a folder");
        }
        place.set("service", service);
        place
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    pub fn set(&self, name: &str, text: &str) {
        fs::write(self.path("state").join(name), text).expect("a file of the state");
    }

    /// Empty for a file that is not there.
    pub fn state(&self, name: &str) -> String {
        fs::read_to_string(self.path("state").join(name)).unwrap_or_default()
    }

    pub fn peak(&self, container: &str, bytes: u64) {
        let folder = self.path("groups").join("docker").join(container);
        fs::create_dir_all(&folder).expect("a folder");
        fs::write(folder.join("memory.peak"), format!("{bytes}\n")).expect("a peak");
    }

    pub fn run(&self, recipe: &Recipe, stop: &Stop) -> Report {
        let program = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fake/docker");
        let bench = Bench {
            engine: Engine::new(program, self.path("state")),
            machine: Machine {
                memory_bytes: 8 << 30,
                processors: 2,
                free_disk_bytes: 0,
                device_groups: Vec::new(),
            },
            folder: self.path("work"),
            groups: self.path("groups"),
            pause: Duration::from_millis(20),
        };
        trial::run(recipe, &bench, stop)
    }

    /// Lets the folder of the test machine be deleted after a run that left files.
    pub fn release(&self) {
        for run in fs::read_dir(self.path("work")).expect("the folder of the work") {
            let owned = run.expect("a run").path().join("binds/owned");
            fs::set_permissions(owned, fs::Permissions::from_mode(0o700)).expect("the right");
        }
    }

    /// No file of a test and nothing on the engine is left.
    pub fn is_clean(&self) -> bool {
        let work = fs::read_dir(self.path("work")).expect("the folder of the work");
        work.count() == 0
            && ["container", "volume", "network"]
                .iter()
                .all(|name| !self.path("state").join(name).exists())
    }
}

/// A port on which `answer` comes back to each request.
pub fn application(answer: &'static str) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let port = listener.local_addr().expect("an address").port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            // The runner can hang up before the answer: a TCP test asks nothing.
            let _ = stream.read(&mut [0_u8; 1024]);
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    port
}

/// A port on which nothing listens.
pub fn closed_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    listener.local_addr().expect("an address").port()
}

/// The shipped entry `name` with `port` in place of `from` and a short time limit.
pub fn recipe(name: &str, (from, port): (&str, u16), limit_seconds: u32) -> Recipe {
    let mut recipe = catalogue::shipped()
        .into_iter()
        .find(|recipe| recipe.folder == name)
        .expect("a shipped entry");
    let moved = |text: String| text.replace(from, &port.to_string());
    recipe.compose = recipe.compose.map(moved);
    recipe.environment = recipe.environment.map(moved);
    recipe.entry = recipe.entry.map(|text| {
        let mut entry: serde_json::Value = serde_json::from_str(&moved(text)).expect("an entry");
        entry["anima"]["test"]["limit_seconds"] = limit_seconds.into();
        entry.to_string()
    });
    recipe
}
