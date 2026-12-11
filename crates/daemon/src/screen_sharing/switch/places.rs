//! Where the switch keeps the bundle and the unit, and where it finds the link (LVS-W4).

use std::path::{Path, PathBuf};

/// The name of the user unit that runs the host.
pub const UNIT: &str = "anima-screen-sharing.service";

/// Where the app package keeps the bundle, below its root or the folder of its programs.
const PACKAGED: &str = "libexec/anima/wayvnc";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    data: PathBuf,
    config: PathBuf,
}

/// The link program and the folder of its device state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub program: PathBuf,
    pub state: PathBuf,
}

impl Places {
    /// The folders of the user from `HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME`.
    #[must_use]
    pub fn of_this_user(env: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let home = env("HOME")
            .map(PathBuf::from)
            .filter(|home| home.is_absolute())?;
        let below = |name: &str, fallback: &str| {
            env(name)
                .map(PathBuf::from)
                .filter(|dir| dir.is_absolute())
                .unwrap_or_else(|| home.join(fallback))
        };
        Some(Self {
            data: below("XDG_DATA_HOME", ".local/share"),
            config: below("XDG_CONFIG_HOME", ".config"),
        })
    }

    /// The copy of the bundle that the unit runs; it stays when the app package changes.
    #[must_use]
    pub fn bundle(&self) -> PathBuf {
        self.data.join("anima/wayvnc")
    }

    #[must_use]
    pub fn wayvnc(&self) -> PathBuf {
        self.bundle().join("bin/wayvnc")
    }

    #[must_use]
    pub fn unit_file(&self) -> PathBuf {
        self.config.join("systemd/user").join(UNIT)
    }

    /// The link of the stable app, else of the nightly app.
    #[must_use]
    pub fn link(&self) -> Option<Link> {
        ["anima", "anima-nightly"].into_iter().find_map(|name| {
            let base = self.data.join(name).join("link");
            let program = base.join("program/anima-link");
            program.is_file().then(|| Link {
                program,
                state: base.join("device"),
            })
        })
    }

    /// The first bundle that holds `bin/wayvnc`: the given folder, the running app package, the
    /// package beside this program, then the copy of an earlier `on`.
    #[must_use]
    pub fn bundle_source(
        &self,
        given: Option<&Path>,
        appdir: Option<&str>,
        daemon: &Path,
    ) -> Option<PathBuf> {
        let packaged = appdir
            .filter(|dir| !dir.is_empty())
            .map(|dir| Path::new(dir).join("usr").join(PACKAGED));
        let beside = daemon
            .parent()
            .and_then(Path::parent)
            .map(|root| root.join(PACKAGED));
        [
            given.map(Path::to_path_buf),
            packaged,
            beside,
            Some(self.bundle()),
        ]
        .into_iter()
        .flatten()
        .find(|folder| folder.join("bin/wayvnc").is_file())
    }
}

/// Whether `daemon` is inside the mounted app package, which goes away when the app stops.
#[must_use]
pub fn packaged(daemon: &Path, appdir: Option<&str>) -> bool {
    appdir.is_some_and(|dir| !dir.is_empty() && daemon.starts_with(dir))
}

/// The user unit: systemd starts the host with the graphical session and restarts it on failure.
#[must_use]
pub fn unit_text(daemon: &Path) -> String {
    format!(
        "# Written by `anima-daemon screen-sharing on` (LVS-W4). `off` removes it.\n\
         [Unit]\n\
         Description=Anima screen sharing: the private WayVNC host\n\
         PartOf=graphical-session.target\n\
         After=graphical-session.target\n\
         StartLimitIntervalSec=300\n\
         StartLimitBurst=5\n\
         \n\
         [Service]\n\
         Type=notify\n\
         ExecStart={} screen-sharing-host --unit\n\
         Restart=on-failure\n\
         RestartSec=10\n\
         TimeoutStartSec=60\n\
         \n\
         [Install]\n\
         WantedBy=graphical-session.target\n",
        daemon.display()
    )
}

/// The one line of `state`.
#[must_use]
pub fn state_line(running: bool, open: bool) -> &'static str {
    match (running, open) {
        (true, true) => "on",
        (false, false) => "off",
        (true, false) => "partly on: the host runs, but port 5900 of the link is closed",
        (false, true) => "partly on: port 5900 of the link is open, but the host is stopped",
    }
}

/// The open ports that `anima-link ports` prints, as `{"open":[22,5900]}`.
#[must_use]
pub fn open_ports(printed: &[u8]) -> Option<Vec<u16>> {
    #[derive(serde::Deserialize)]
    struct Printed {
        open: Vec<u16>,
    }
    serde_json::from_slice::<Printed>(printed)
        .ok()
        .map(|printed| printed.open)
}
