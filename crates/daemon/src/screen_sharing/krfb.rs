//! krfb on this computer: where it is, its version, its user unit and its port (LVS-002,
//! LVS-004, LVS-D1). Each command runs with a deadline; nothing here logs.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::process::Command;

/// The name of krfb's user unit.
pub const UNIT: &str = "krfb.service";

/// The first krfb version with the restore token of the portal (LVS-D1).
const RESTORE_TOKEN_SINCE: (u32, u32) = (24, 2);

/// How long one `systemctl` or `dpkg-query` may take.
const COMMAND_DEADLINE: Duration = Duration::from_secs(20);

/// The places and programs that the setup uses; the tests point them at a temporary folder.
#[derive(Clone, Debug)]
pub struct Host {
    /// The user's configuration folder (`$XDG_CONFIG_HOME`, or `~/.config`).
    pub config: PathBuf,
    /// The folder of Qt plugins that holds the patched `krfb/framebuffer/pw.so` (LVS-D1).
    pub plugins: PathBuf,
    /// The value of `PATH` where krfb is looked for.
    pub path: OsString,
    /// The programs `systemctl` and `dpkg-query`.
    pub tools: Tools,
    /// Where krfb listens when it runs.
    pub listen: std::net::SocketAddr,
}

#[derive(Clone, Debug)]
pub struct Tools {
    pub systemctl: PathBuf,
    pub dpkg_query: PathBuf,
}

/// What the daemon found of krfb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub binary: Option<PathBuf>,
    pub unit: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("`{0}` could not start: {1}")]
    Start(&'static str, std::io::ErrorKind),
    #[error("`{0}` did not end within 20 seconds")]
    Deadline(&'static str),
    #[error("`{0}` ended with status {1}")]
    Status(&'static str, i32),
}

impl Host {
    /// The host of the user that runs the daemon, from its environment; `None` with no home.
    #[must_use]
    pub fn of_this_user(env: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let home = PathBuf::from(env("HOME").filter(|home| !home.is_empty())?);
        let config = env("XDG_CONFIG_HOME")
            .filter(|dir| Path::new(dir).is_absolute())
            .map_or_else(|| home.join(".config"), PathBuf::from);
        let path = OsString::from(env("PATH").unwrap_or_else(|| "/usr/bin:/bin".to_owned()));
        let tool =
            |name: &str| on_path(&path, name).unwrap_or_else(|| Path::new("/usr/bin").join(name));
        Some(Self {
            config,
            plugins: home.join(".local/lib/krfb-qtplugins"),
            tools: Tools {
                systemctl: tool("systemctl"),
                dpkg_query: tool("dpkg-query"),
            },
            path,
            listen: ([127, 0, 0, 1], 5900).into(),
        })
    }

    #[must_use]
    pub fn krfbrc(&self) -> PathBuf {
        self.config.join("krfbrc")
    }

    #[must_use]
    pub fn unit_file(&self) -> PathBuf {
        self.config.join("systemd/user").join(UNIT)
    }

    /// The patched plugin, when it is installed (LVS-D1).
    #[must_use]
    pub fn patched_plugin(&self) -> Option<&Path> {
        self.plugins
            .join("krfb/framebuffer/pw.so")
            .is_file()
            .then_some(self.plugins.as_path())
    }

    /// krfb on `PATH`, and whether its user unit exists (LVS-002); `None` when neither.
    #[must_use]
    pub fn find(&self) -> Option<Found> {
        let found = Found {
            binary: on_path(&self.path, "krfb"),
            unit: self.unit_file().is_file(),
        };
        (found.binary.is_some() || found.unit).then_some(found)
    }

    /// Whether the installed krfb is older than 24.02 and so needs the patched plugin
    /// (LVS-D1); `None` when the package manager does not know its version.
    pub async fn needs_restore_plugin(&self) -> Option<bool> {
        let output = Command::new(&self.tools.dpkg_query)
            .args(["-W", "-f=${Version}", "krfb"])
            .kill_on_drop(true)
            .output();
        let output = tokio::time::timeout(COMMAND_DEADLINE, output)
            .await
            .ok()?
            .ok()?;
        let text = String::from_utf8(output.stdout).ok()?;
        let version = output.status.success().then(|| release(&text)).flatten()?;
        Some(version < RESTORE_TOKEN_SINCE)
    }

    /// `systemctl --user <verb> krfb.service`, or `daemon-reload` with no unit.
    ///
    /// # Errors
    /// [`CommandError`] when it cannot start, takes too long or fails.
    pub async fn systemctl(&self, verb: &'static str) -> Result<(), CommandError> {
        let mut command = Command::new(&self.tools.systemctl);
        command.args(["--user", verb]);
        if verb != "daemon-reload" {
            command.arg(UNIT);
        }
        command.kill_on_drop(true);
        let status = tokio::time::timeout(COMMAND_DEADLINE, command.status())
            .await
            .map_err(|_| CommandError::Deadline(verb))?
            .map_err(|error| CommandError::Start(verb, error.kind()))?;
        if status.success() {
            Ok(())
        } else {
            Err(CommandError::Status(verb, status.code().unwrap_or(-1)))
        }
    }

    /// Whether krfb accepts a connection at its address within `wait`, tried every half second.
    pub async fn listens_within(&self, wait: Duration) -> bool {
        let end = tokio::time::Instant::now() + wait;
        loop {
            let attempt = tokio::net::TcpStream::connect(self.listen);
            if let Ok(Ok(_)) = tokio::time::timeout(Duration::from_secs(2), attempt).await {
                return true;
            }
            if tokio::time::Instant::now() >= end {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
}

/// The user unit that runs krfb with no dialog of its own, modelled on the unit of the first
/// computer (LVS-004). `plugins` names the folder of the patched plugin (LVS-D1).
#[must_use]
pub fn unit_text(binary: &Path, plugins: Option<&Path>) -> String {
    let plugin_line = plugins.map_or_else(String::new, |dir| {
        format!(
            "# The patched pw plugin (portal restore token, LVS-D1) for a krfb older than 24.02.\nEnvironment=QT_PLUGIN_PATH={}\n",
            dir.display()
        )
    });
    format!(
        "[Unit]\n\
         Description=krfb VNC server for Anima screen sharing\n\
         PartOf=graphical-session.target\n\
         After=graphical-session.target\n\
         \n\
         [Service]\n\
         Environment=QT_QPA_PLATFORM=wayland;xcb\n\
         {plugin_line}\
         ExecStart={} --nodialog\n\
         Restart=on-failure\n\
         RestartSec=5\n\
         \n\
         [Install]\n\
         WantedBy=graphical-session.target\n",
        binary.display()
    )
}

/// The major and minor release of a package version such as `4:23.08.5-0ubuntu3`.
#[must_use]
pub fn release(version: &str) -> Option<(u32, u32)> {
    let upstream = version
        .trim()
        .rsplit_once(':')
        .map_or(version.trim(), |(_, rest)| rest);
    let mut parts = upstream.split(['.', '-', '+', '~']);
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

fn on_path(path: &OsString, name: &str) -> Option<PathBuf> {
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}
