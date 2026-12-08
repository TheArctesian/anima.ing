//! The connection of the daemon to the jobs program (task W4): a local socket whose peer must be
//! the system user of the jobs on Linux (PRO-065) and root on a Mac (PRO-022). The daemon gives
//! the jobs program no token of Anima; it gives the value of each secret of a job after the
//! isolation exists (K10 Section 8).

use std::{
    net::IpAddr,
    path::{Path, PathBuf},
    time::Duration,
};

#[cfg(target_os = "linux")]
use crate::units::jobs::uid_in;
use anima_jobs::frame;
use daemon_core::work::socket::{Ask, Job, Purpose, Told};
use tokio::{
    io::{AsyncWriteExt as _, BufReader},
    net::{
        UnixStream,
        unix::{OwnedReadHalf, OwnedWriteHalf},
    },
};

/// The longest answer to `ready`, which removes what an earlier job left.
const READY_WAIT: Duration = Duration::from_secs(150);

/// The longest answer to `prepare`.
const PREPARE_WAIT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug)]
pub(super) struct JobsProgram {
    socket: PathBuf,
    uid: u32,
}

/// What the jobs program said to `ready`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Readiness {
    pub(super) ready: bool,
    pub(super) clean: bool,
}

/// The two halves of the connection of one attempt.
pub(super) struct Session {
    pub(super) reader: BufReader<OwnedReadHalf>,
    pub(super) writer: OwnedWriteHalf,
}

impl JobsProgram {
    /// The jobs program of this machine; `None` when the admin step did not make its user.
    #[cfg(target_os = "linux")]
    pub(super) fn of_machine() -> Option<Self> {
        use daemon_core::work::socket::{SOCKET, USER};

        let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
        Some(Self::at(Path::new(SOCKET), uid_in(&passwd, USER)?))
    }

    /// The jobs program of this Mac; `None` while the setting "native jobs" is off: the admin
    /// step `anima-daemon jobs on` did not write the settings of root for this user (PRO-024).
    #[cfg(target_os = "macos")]
    pub(super) fn of_machine() -> Option<Self> {
        use anima_jobs::native::settings::Settings;
        use daemon_core::work::native::{SETTINGS, SOCKET};

        let settings = Settings::read(Path::new(SETTINGS)).ok()?;
        let daemon = rustix::process::getuid().as_raw();
        (settings.daemon_uid == daemon).then(|| Self::at(Path::new(SOCKET), 0))
    }

    pub(super) fn at(socket: &Path, uid: u32) -> Self {
        Self {
            socket: socket.to_path_buf(),
            uid,
        }
    }

    async fn connect(&self) -> Option<Session> {
        let stream = UnixStream::connect(&self.socket).await.ok()?;
        if stream.peer_cred().ok()?.uid() != self.uid {
            return None;
        }
        let (reader, writer) = stream.into_split();
        Some(Session {
            reader: BufReader::new(reader),
            writer,
        })
    }

    /// `None` when the jobs program does not answer.
    pub(super) async fn ready(&self, hub: Vec<IpAddr>) -> Option<Readiness> {
        let exchange = async {
            let mut session = self.connect().await?;
            frame::write(&mut session.writer, &Ask::Ready { hub })
                .await
                .ok()?;
            match frame::read(&mut session.reader).await.ok()?? {
                Told::Ready { ready, clean } => Some(Readiness { ready, clean }),
                _ => None,
            }
        };
        tokio::time::timeout(READY_WAIT, exchange).await.ok()?
    }

    /// The session of an attempt whose isolation exists; `None` when there is none
    /// (`no_isolation`).
    pub(super) async fn prepare(&self, job: Job) -> Option<Session> {
        let exchange = async {
            let mut session = self.connect().await?;
            let ask = Ask::Prepare { job: Box::new(job) };
            frame::write(&mut session.writer, &ask).await.ok()?;
            match frame::read(&mut session.reader).await.ok()?? {
                Told::Prepared => Some(session),
                _ => None,
            }
        };
        tokio::time::timeout(PREPARE_WAIT, exchange).await.ok()?
    }
}

impl Session {
    /// Gives the value of one secret; it goes as counted bytes after its line, never in a line.
    pub(super) async fn secret(&mut self, purpose: Purpose, value: &[u8]) -> bool {
        let ask = Ask::Secret {
            purpose,
            bytes: value.len(),
        };
        frame::write(&mut self.writer, &ask).await.is_ok()
            && self.writer.write_all(value).await.is_ok()
            && self.writer.flush().await.is_ok()
    }
}

/// Asks once; a lost connection stops the job too.
pub(super) async fn tell(writer: &mut OwnedWriteHalf, ask: &Ask) -> bool {
    frame::write(writer, ask).await.is_ok()
}
