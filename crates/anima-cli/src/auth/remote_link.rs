//! The persistent private link of a standalone CLI. An existing app-owned unit is never replaced.
use super::device::ended;
use crate::{
    failure::Failure,
    hub::{Origin, account::Access},
    private_file,
};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tokio::{io::AsyncWriteExt as _, process::Command};

pub(crate) struct RemoteLink {
    dir: PathBuf,
    program: PathBuf,
    installed: bool,
}

/// Where the hub is reached through the link of the command line.
///
/// # Errors
/// A configuration folder whose path is not text or not absolute.
pub(crate) fn origin(config: &Path) -> Result<Origin, Failure> {
    let socket = config.join("hosted").join("link.sock");
    let socket = socket
        .to_str()
        .ok_or_else(|| ended("The socket path is not text."))?;
    Origin::parse(&format!("unix:{socket}")).map_err(|_| ended("The link socket path is invalid."))
}

impl RemoteLink {
    pub(super) async fn prepare(config: &Path) -> Result<Self, Failure> {
        if !cfg!(unix) {
            return Err(ended("Use the Anima app to sign in this Windows computer."));
        }
        #[cfg(unix)]
        if rustix::process::getuid().is_root() {
            return Err(ended("Install Anima as a dedicated user, not root."));
        }
        let program = std::env::current_exe()
            .ok()
            .and_then(|path| link_beside(&path))
            .ok_or_else(|| {
                ended("Install Anima's CLI and private link together using the Anima installer.")
            })?;
        #[cfg(target_os = "linux")]
        user_services().await?;
        let dir = config.join("hosted");
        let mut link = Self {
            dir,
            program,
            installed: false,
        };
        link.check_unit().await?;
        Ok(link)
    }

    async fn check_unit(&mut self) -> Result<(), Failure> {
        let link = self;
        let shown = link.command(&["unit", "show"], None).await?;
        let shown: serde_json::Value = serde_json::from_slice(&shown)
            .map_err(|_| ended("The installed link could not be checked."))?;
        if shown["installed"].as_bool() == Some(true) {
            let file = shown["file"]
                .as_str()
                .ok_or_else(|| ended("The installed link has no unit path."))?;
            let contents = std::fs::read_to_string(file)
                .map_err(|_| ended("The installed link unit could not be read."))?;
            let state = link.dir.join("state");
            let socket = link.dir.join("link.sock");
            if !link.dir.join("installed").is_file()
                || !contents.contains(&state.display().to_string())
                || !contents.contains(&socket.display().to_string())
                || !contents.contains(&link.program.display().to_string())
            {
                return Err(ended(
                    "An existing Anima link manages this computer. Sign in through the Anima app, or keep using its installed CLI context.",
                ));
            }
            link.installed = true;
        }
        Ok(())
    }

    /// Joins the hub of `access` and starts the link. `again` replaces the hub that it joined before.
    pub(crate) async fn connect(mut self, access: &Access, again: bool) -> Result<Origin, Failure> {
        self.check_unit().await?;
        let joined_now = self.join(access, again).await?;
        let state = self.dir.join("state");
        let state = state
            .to_str()
            .ok_or_else(|| ended("The link path is not text."))?;
        let socket = self.dir.join("link.sock");
        let origin = origin(
            self.dir
                .parent()
                .ok_or_else(|| ended("The link has no configuration folder."))?,
        )?;
        self.check_unit().await?;
        // A running link is restarted only for a new hub: one that it cannot reach now is not its
        // fault. One that was installed and does not run is installed again, which starts it.
        if self.installed && !joined_now && runs(&socket) {
            crate::hub::account::wait_for_link(&origin).await?;
            return Ok(origin);
        }
        let socket = socket
            .to_str()
            .ok_or_else(|| ended("The socket path is not text."))?;
        let listener = std::net::TcpListener::bind("127.0.0.1:0")
            .map_err(|_| ended("A local port could not be reserved."))?;
        let listen = listener
            .local_addr()
            .map_err(|_| ended("A local port could not be read."))?
            .to_string();
        drop(listener);
        private_file::write(&self.dir, "installed", b"1")
            .map_err(|_| ended("The link installation could not be recorded."))?;
        self.command(
            &[
                "unit",
                "install",
                "-state",
                state,
                "-listen",
                &listen,
                "-daemon-socket",
                socket,
            ],
            None,
        )
        .await?;
        private_file::write(&self.dir, "installed", b"1")
            .map_err(|_| ended("The link installation could not be recorded."))?;
        crate::hub::account::wait_for_link(&origin).await?;
        Ok(origin)
    }

    /// Whether the link joined now, and not before.
    async fn join(&self, access: &Access, again: bool) -> Result<bool, Failure> {
        let binding = private_file::read(&self.dir.join("hub"))
            .map_err(|_| ended("The link's saved account could not be read."))?;
        let elsewhere = binding
            .as_ref()
            .is_some_and(|hub| hub.as_slice() != access.hub.as_bytes());
        let joined = self.dir.join("joined").is_file();
        if elsewhere && !again {
            return Err(ended(
                "This computer's link belongs to another hub. To move this computer, run: anima daemon install --hosted --move",
            ));
        }
        if access.invite.is_some() && joined && !again {
            return Err(ended(
                "This link is already joined. Use the computer name of its first sign-in. If you removed this computer in Anima, run: anima daemon install --hosted --move",
            ));
        }
        if access.invite.is_none() && (elsewhere || !joined) {
            return Err(ended(
                "Another computer of your hub has this name already. Run the same command again with a name of its own: add --computer NAME, or end the install line with: sh -s -- --computer NAME",
            ));
        }
        private_file::write(&self.dir, "hub", access.hub.as_bytes())
            .map_err(|_| ended("The private link directory could not be written."))?;
        let state = self.dir.join("state");
        let state = state
            .to_str()
            .ok_or_else(|| ended("The link path is not text."))?;
        let Some(invite) = &access.invite else {
            return Ok(false);
        };
        self.command(&["join", "-state", state], Some(invite))
            .await?;
        private_file::write(&self.dir, "joined", b"1")
            .map_err(|_| ended("The joined link could not be recorded."))?;
        Ok(true)
    }

    async fn command(&self, args: &[&str], input: Option<&str>) -> Result<Vec<u8>, Failure> {
        let mut child = Command::new(&self.program)
            .args(args)
            .kill_on_drop(true)
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| ended("The private link could not start."))?;
        if let Some(input) = input {
            let mut stdin = child
                .stdin
                .take()
                .ok_or_else(|| ended("The link could not read its invitation."))?;
            stdin
                .write_all(input.as_bytes())
                .await
                .map_err(|_| ended("The link refused its invitation."))?;
            stdin
                .write_all(b"\n")
                .await
                .map_err(|_| ended("The link refused its invitation."))?;
        }
        let result = tokio::time::timeout(Duration::from_secs(45), child.wait_with_output())
            .await
            .map_err(|_| ended("The private link timed out."))?
            .map_err(|_| ended("The private link did not finish."))?;
        if !result.status.success() {
            return Err(ended(
                "The private link refused setup. Check the user service manager and retry.",
            ));
        }
        Ok(result.stdout)
    }
}

/// Whether the link has its socket open. The file of a link that stopped refuses the connection.
#[cfg(unix)]
fn runs(socket: &Path) -> bool {
    std::os::unix::net::UnixStream::connect(socket).is_ok()
}

#[cfg(not(unix))]
fn runs(_socket: &Path) -> bool {
    false
}

/// The link and the daemon are services of this user. A shell of `su` or `sudo` has no session with
/// them, so this is asked before a person approves anything.
#[cfg(target_os = "linux")]
async fn user_services() -> Result<(), Failure> {
    let session = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|folder| !folder.is_empty())
        .unwrap_or_else(|| format!("/run/user/{}", rustix::process::getuid().as_raw()).into());
    let answered = Command::new("systemctl")
        .args(["--user", "show", "--property=Version"])
        .env("XDG_RUNTIME_DIR", session)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|status| status.success());
    if answered {
        return Ok(());
    }
    Err(ended(
        "Anima runs as services of this user, and this terminal cannot reach them. Log in as this user, for example with ssh and not with su or sudo, and run the same command again.",
    ))
}

/// The `anima-link` in the folder of the real program. macOS gives the path of the symbolic link that
/// started the program, and the app puts only that link on the `PATH`.
fn link_beside(program: &Path) -> Option<PathBuf> {
    let link = program.canonicalize().ok()?.with_file_name("anima-link");
    link.is_file().then_some(link)
}

#[cfg(all(test, unix))]
mod tests;
