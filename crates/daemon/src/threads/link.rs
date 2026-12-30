//! The daemon side of the socket of the holder: it starts the holder when none answers, checks
//! that the socket file is of this user before it connects (THR-128), sends commands with IDs
//! and gives the events of the holder in order.

use std::io;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use std::pin::Pin;

use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

use super::holder::SOCKET;
use super::tree::identity::Process;
use super::wire::GitReadRoot;

mod channel;
pub(super) use channel::Origin;
mod git_reads;
pub(super) mod replaced;
mod startup;
use super::wire::{self, Action, Command, Event, MAX_FRAME};
use git_reads::GitReads;
pub(super) use git_reads::LiveRoots;

#[derive(Debug, thiserror::Error)]
pub enum LinkError {
    #[error("the socket of the holder: {0}")]
    Io(#[from] io::Error),
    #[error("the socket of the holder is not a socket of this user with mode 0600")]
    NotOurs,
    #[error("the holder did not answer in time")]
    NoHolder,
}

/// A connection to the holder.
pub struct HolderLink {
    writer: Pin<Box<dyn AsyncWrite + Send + Sync>>,
    next: u64,
    git_reads: GitReads,
    remote_root: Option<(PathBuf, rustls::pki_types::CertificateDer<'static>)>,
    /// The events of the holder, in the order it sent them.
    pub events: mpsc::Receiver<Event>,
}

impl HolderLink {
    /// Connects to the holder in `dir`, after a check of the owner and the mode of the socket
    /// file, and sends `Hello`. The IDs of the commands start at the microseconds of the clock,
    /// so that a daemon that starts again never uses an ID of the one before it (H10).
    ///
    /// # Errors
    /// [`LinkError::NotOurs`] for a socket of a different user or mode; an I/O error when no
    /// holder listens.
    pub async fn connect(dir: &Path) -> Result<Self, LinkError> {
        Self::connect_with(dir, None).await
    }

    async fn connect_with(
        dir: &Path,
        client: Option<(
            rustls::ClientConfig,
            rustls::pki_types::CertificateDer<'static>,
        )>,
    ) -> Result<Self, LinkError> {
        let remote_peer = client.is_some();
        let socket = dir.join(if remote_peer {
            super::holder_channel::SOCKET
        } else {
            SOCKET
        });
        let metadata = std::fs::symlink_metadata(&socket)?;
        let ours = metadata.uid() == rustix::process::getuid().as_raw()
            && metadata.permissions().mode().trailing_zeros() >= 6
            && std::os::unix::fs::FileTypeExt::is_socket(&metadata.file_type());
        if !ours {
            return Err(LinkError::NotOurs);
        }
        let stream = UnixStream::connect(&socket).await?;
        let holder = stream
            .peer_cred()
            .ok()
            .filter(|peer| peer.uid() == rustix::process::getuid().as_raw())
            .and_then(|peer| Process::peer(&stream, peer.pid()));

        let git_reads = GitReads::new(holder);
        let observed = git_reads.clone();
        let (config, root) = client.unzip();
        let (reading, writer) = channel::open(stream, config).await?;
        let (sender, events) = mpsc::channel(1024);
        tokio::spawn(observe(reading, sender, observed));
        let first = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |since| {
                u64::try_from(since.as_micros()).unwrap_or(u64::MAX / 2)
            });
        let mut link = Self {
            writer,
            next: first,
            events,
            git_reads,
            remote_root: root.map(|root| (dir.to_owned(), root)),
        };
        link.send(Action::Hello {
            version: wire::VERSION,
            git_reads: link.git_reads.negotiated(),
        })
        .await?;
        Ok(link)
    }

    pub(super) fn origin(&self) -> Origin {
        Origin::of(self.remote_root.as_ref().map(|(_, root)| root))
    }

    pub(super) async fn current_remote_peer(&self) -> bool {
        let Some((dir, expected)) = &self.remote_root else {
            return false;
        };
        let dir = dir.clone();
        let root = tokio::task::spawn_blocking(move || {
            super::holder_channel::Issuer::at(&dir).map(|issuer| issuer.root())
        })
        .await;
        root.ok().flatten().as_ref() == Some(expected)
    }

    pub(super) fn suppress_git_root(&self, thread: &str) {
        self.git_reads.suppress(thread);
    }

    pub(super) fn git_roots(&self) -> Option<LiveRoots> {
        LiveRoots::of(&self.git_reads)
    }

    pub(super) fn with_git_root<T>(
        &self,
        from: &LiveRoots,
        root: &GitReadRoot,
        run: impl FnOnce() -> T,
    ) -> Option<T> {
        from.with_current(&self.git_reads, root, run)
    }

    /// Sends one command and gives its ID.
    ///
    /// # Errors
    /// The I/O error when the holder is gone.
    pub async fn send(&mut self, action: Action) -> io::Result<u64> {
        let command = self.prepare(action);
        self.resend(&command).await?;
        Ok(command.id)
    }

    /// Gives `action` the next ID, to be sent with [`Self::resend`].
    pub fn prepare(&mut self, action: Action) -> Command {
        let id = self.next;
        self.next += 1;
        Command { id, action }
    }

    /// The ID that the next command takes.
    #[must_use]
    pub const fn next_id(&self) -> u64 {
        self.next
    }

    /// Goes on from the IDs of a link before this one, so that a clock that went back never
    /// gives an ID that the holder already answered (H10).
    pub fn go_on_from(&mut self, next: u64) {
        self.next = self.next.max(next);
    }

    /// Sends a command again with its own ID; the holder does it one time (H10).
    ///
    /// # Errors
    /// The I/O error when the holder is gone.
    pub async fn resend(&mut self, command: &Command) -> io::Result<()> {
        self.writer.write_all(wire::frame(command).as_bytes()).await
    }
}

async fn observe(
    reading: impl AsyncRead + Unpin,
    sender: mpsc::Sender<Event>,
    git_reads: GitReads,
) {
    let limit = u64::try_from(MAX_FRAME)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut lines = BufReader::new(reading).take(limit);
    let mut line = Vec::new();
    loop {
        line.clear();
        lines.set_limit(limit);
        match lines.read_until(b'\n', &mut line).await {
            Ok(0) | Err(_) => break,
            Ok(_) if !line.ends_with(b"\n") => break,
            Ok(_) => {}
        }
        let Some(event) = wire::parse::<Event>(line.trim_ascii_end()) else {
            break;
        };
        git_reads.observe(&event);
        if sender.send(event).await.is_err() {
            break;
        }
    }
    git_reads.disconnect();
}

/// Starts `program holder <dir>` with an empty environment, no open input or output, and a
/// process group of its own, so that the end of the daemon does not end it (THR-113). The
/// holder takes the lock of the folder; a second one ends at once. It runs at normal priority,
/// and so does each agent program it starts ([`super::priority`]).
///
/// # Errors
/// The I/O error when the program cannot start.
pub fn start_holder(program: &Path, dir: &Path) -> io::Result<()> {
    if let Some(daemon_dir) = dir.parent()
        && let Err(error) = super::program::wall_check(daemon_dir)
    {
        // The holder has no log; each agent program it would start is refused (R-782).
        tracing::warn!(%error, "no agent program can start on this computer");
    }
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    if crate::linux_role::start_holder(
        dir.parent()
            .ok_or(LinkError::NotOurs)
            .map_err(io::Error::other)?,
    )? {
        return Ok(());
    }
    let mut command = std::process::Command::new(program);
    command
        .arg("holder")
        .arg(dir)
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    #[cfg(target_os = "linux")]
    holder_runtime(&mut command, rustix::process::geteuid().as_raw());
    let mut child = super::holder_channel::start(&mut command, dir)?;
    // The thread lifts the holder before it waits for it, so the pid stays the holder's; then
    // the daemon reaps the holder when it ends, so that it leaves no zombie.
    std::thread::spawn(move || {
        super::priority::lift(&mut child);
        child.wait()
    });
    Ok(())
}

async fn connect_runner(dir: &Path) -> Result<HolderLink, LinkError> {
    let at = dir.to_owned();
    let client = tokio::task::spawn_blocking(move || {
        let Some(issuer) = super::holder_channel::Issuer::transport(&at)? else {
            return Ok(None);
        };
        let client = issuer.client().ok_or(LinkError::NotOurs)?;
        Ok::<_, LinkError>(Some((client, issuer.root())))
    })
    .await
    .map_err(io::Error::other)??;
    HolderLink::connect_with(dir, client).await
}

/// Connects to the holder of `dir`, and starts one first when none answers.
///
/// # Errors
/// [`LinkError::NoHolder`] when no holder answers within a few seconds of its start.
pub async fn reach(program: &Path, dir: &Path) -> Result<HolderLink, LinkError> {
    let first = connect_runner(dir).await;
    let replaced = first
        .as_ref()
        .err()
        .is_some_and(replaced::of_other_enrolment);
    if let Some(link) = startup::connection_attempt(first)? {
        return Ok(link);
    }
    if replaced {
        replaced::end(dir).await;
    }
    let program = program.to_owned();
    let folder = dir.to_owned();
    tokio::task::spawn_blocking(move || start_holder(&program, &folder))
        .await
        .map_err(io::Error::other)??;
    for _ in 0..100 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if let Some(link) = startup::connection_attempt(connect_runner(dir).await)? {
            return Ok(link);
        }
    }
    Err(LinkError::NoHolder)
}

/// The folder of the holder below the folder of the daemon.
#[must_use]
pub fn folder(daemon_dir: &Path) -> PathBuf {
    daemon_dir.join("threads")
}

/// The longest wait between two tries to reach the holder.
const RETRY_MOST: std::time::Duration = std::time::Duration::from_secs(30);

/// The link to the holder; while none answers, it tries again, each time a little later.
pub async fn reach_patiently(program: &Path, dir: &Path) -> HolderLink {
    let startup = startup::Startup::new(dir);
    let mut wait = std::time::Duration::from_secs(1);
    loop {
        match reach(program, dir).await {
            Ok(link) => return link,
            Err(error) => {
                startup.failed(&error);
                tracing::warn!(%error, "the holder did not answer; trying again");
            }
        }
        tokio::time::sleep(wait).await;
        wait = (wait * 2).min(RETRY_MOST);
    }
}
pub(super) fn control_folder(daemon_dir: &Path) -> std::io::Result<PathBuf> {
    let dir = folder(daemon_dir);
    // A socket path has a limit of about 100 bytes (104 on a Mac, 108 on Linux).
    if dir.join(agent_threads::control::SOCKET).as_os_str().len() > 100 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "the folder of the daemon is too long for a socket path (more than 100 bytes)",
        ));
    }
    Ok(dir)
}

/// Resolve the model inventory and key store for the holder's user. The
/// program itself starts with its own cleared and explicitly bound environment.
#[cfg(target_os = "linux")]
pub(crate) fn holder_runtime(command: &mut std::process::Command, uid: u32) {
    command
        .env("XDG_RUNTIME_DIR", format!("/run/user/{uid}"))
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path=/run/user/{uid}/bus"),
        );
}
