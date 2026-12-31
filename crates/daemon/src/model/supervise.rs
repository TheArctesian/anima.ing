//! The servers of the node and their supervision (Section 9, CAG-005, RTC-002, RTC-006).
mod history;

use std::collections::BTreeMap;
use std::time::Duration;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::loopback::{self, Verdict, Watch};
use daemon_core::model_work::names::Word as _;
use daemon_core::model_work::releases::{Release, catalog::Bundle};
use daemon_core::model_work::supervision::{Next, Supervision};
use uuid::Uuid;

use super::address::{self, Publication};
use super::server::{self, Escaped, Launch, Running};
use super::{folders, sockets};

pub const READY_SECONDS: u64 = 120;
pub const TEMPORARY_BYTES: u64 = 2 << 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerState {
    Starting,
    Ready,
    Restarting,
    Failed(Cause),
    Stopped,
}

impl ServerState {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Ready => "ready",
            Self::Restarting => "restarting",
            Self::Failed(_) => "failed",
            Self::Stopped => "stopped",
        }
    }
}

pub struct Server {
    pub release: Release,
    pub(super) bundle: Option<Bundle>,
    pub runtime: &'static str,
    /// Each start gets a new port; `None` when no port is free.
    pub launch: Box<dyn Fn() -> Option<(Launch, u16)> + Send>,
    pub running: Option<(Running, u16)>,
    pub record: Supervision,
    pub state: ServerState,
    pub since: u64,
    pub restart_at: Option<u64>,
    pub(super) watch: Watch,
}

#[derive(Default)]
pub struct Servers {
    pub(super) history: history::History,
    /// Only a router created for an automatic request may be replaced on load failure.
    pub(super) automatic: Option<Uuid>,
    pub map: BTreeMap<Uuid, Server>,
    publication: Option<Publication>,
}

/// Why the sockets of a server gave no answer.
enum Silent {
    Ended(std::process::ExitStatus),
    Unread(std::io::Error),
}

/// A tree or a table that does not read counts as exposed.
pub(super) async fn verdict_of(running: &mut Running, port: u16) -> (Verdict, bool) {
    inspect(running, port)
        .await
        .unwrap_or_else(|_| (Verdict::Exposed(unreadable()), false))
}

/// The leader can exit between `try_wait` and the socket read. Only a confirmed
/// exit with an empty tree is a crash. Never retry a detected exposure or
/// treat an unreadable live tree as a start failure.
async fn inspect(running: &mut Running, port: u16) -> Result<(Verdict, bool), Silent> {
    running.listener_verified = false;
    if let Ok(Some(status)) = running.child.try_wait() {
        return Err(Silent::Ended(status));
    }
    let members = match running.poll().await {
        Ok(members) => members,
        Err(error) if Escaped::is(&error) => {
            crate::report::model_server_escaped(&error);
            return Ok((Verdict::Exposed(unreadable()), false));
        }
        Err(error) => return Err(Silent::Unread(error)),
    };
    let table = match sockets::table(&members).await {
        Ok(table) => table,
        Err(error) => {
            if let Ok(Some(status)) = running.child.try_wait()
                && running.poll().await.is_ok_and(|tree| tree.is_empty())
            {
                return Err(Silent::Ended(status));
            }
            return Err(Silent::Unread(error));
        }
    };
    let answer = (loopback::verdict(&table), loopback::listens(&table, port));
    running.listener_verified = answer == (Verdict::Loopback, true);
    Ok(answer)
}

fn unreadable() -> loopback::Socket {
    loopback::Socket {
        protocol: loopback::Protocol::Tcp,
        address: std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED),
        port: 0,
    }
}

impl Server {
    async fn launch_now(&mut self, now: u64) -> Result<(), Cause> {
        let (launch, port) = (self.launch)().ok_or(Cause::StartFailed)?;
        super::install::verify(&launch.program, self.bundle).await?;
        let running = server::spawn(&launch).await?;
        self.running = Some((running, port));
        self.watch = Watch::default();
        self.state = ServerState::Starting;
        self.since = now;
        self.restart_at = None;
        Ok(())
    }

    async fn end(&mut self, state: ServerState) {
        if let Some((mut running, _)) = self.running.take() {
            server::kill(&mut running).await;
        }
        self.state = state;
    }

    /// `Some` when the server ended.
    async fn look(&mut self, now: u64, temporary_bytes: u64) -> Option<()> {
        let (running, port) = self.running.as_mut()?;
        let read = match inspect(running, *port).await {
            Ok(answer) => Some(answer),
            Err(Silent::Unread(error)) => {
                if !self.watch.is_unread() {
                    crate::report::model_sockets_unread(self.runtime, &error);
                }
                None
            }
            Err(Silent::Ended(status)) => {
                let failure = running.launch_failure(status);
                // The whole tree ends, so no child keeps a listener that the loopback check no longer reads.
                if let Some((mut running, _)) = self.running.take() {
                    server::kill(&mut running).await;
                }
                if let Some(cause) = failure {
                    self.state = ServerState::Failed(cause);
                    return None;
                }
                return Some(());
            }
        };
        let verdict = read.map(|(verdict, _)| verdict);
        if self.watch.must_end(verdict, now) {
            if let Some(Verdict::Exposed(socket)) = verdict {
                crate::report::model_server_exposed(self.runtime, &socket);
            } else {
                crate::report::model_server_unread(self.runtime);
            }
            self.end(ServerState::Failed(Cause::Listener)).await;
            return None;
        }
        // Nobody gets its address meanwhile: `inspect` took back that the listener is verified.
        let (_, listens) = read?;
        if temporary_bytes > TEMPORARY_BYTES {
            self.end(ServerState::Failed(Cause::LimitDisk)).await;
            return None;
        }
        if listens && self.state != ServerState::Ready {
            self.state = ServerState::Ready;
            self.record.ready(now);
        } else if !listens && now.saturating_sub(self.since) > READY_SECONDS {
            self.end(ServerState::Restarting).await;
            return Some(());
        }
        self.record.tick(now);
        None
    }

    pub async fn cycle(&mut self, now: u64, temporary_bytes: u64) {
        if matches!(self.state, ServerState::Failed(_) | ServerState::Stopped) {
            return;
        }
        if self.look(now, temporary_bytes).await.is_some() {
            self.state = match self.record.ended(now) {
                Next::RestartAt(at) => {
                    self.restart_at = Some(at);
                    ServerState::Restarting
                }
                Next::Failed => ServerState::Failed(Cause::StartFailed),
            };
        }
        if self.restart_at.is_some_and(|at| at <= now) && self.launch_now(now).await.is_err() {
            self.state = ServerState::Failed(Cause::StartFailed);
        }
    }
}

/// The servers of the node, shared by the claims and the 15-second check (SF-259).
pub type Shared = std::sync::Arc<tokio::sync::Mutex<Servers>>;

impl Servers {
    pub(crate) fn publishing(publication: Option<Publication>) -> Self {
        Self {
            publication,
            ..Self::default()
        }
    }

    pub(crate) fn clear_publication(&self) {
        if let Some(publication) = &self.publication {
            publication.clear();
        }
    }

    pub(super) fn ready_server(&mut self, id: Uuid, server: Server) {
        if let Some(publication) = &self.publication {
            publication.server(id, address_server(id, &server));
        }
        self.map.insert(id, server);
    }

    /// Starts `server` and waits until it listens; the caller holds no lock meanwhile, so the
    /// check of the other servers goes on.
    ///
    /// # Errors
    /// `listener`, `start_failed` or `limit_disk`.
    pub async fn ready(mut server: Server, clock: impl Fn() -> u64) -> Result<Server, Cause> {
        server.record.started();
        server.launch_now(clock()).await?;
        loop {
            let now = clock();
            if server.look(now, 0).await.is_some() {
                server.state = ServerState::Failed(Cause::StartFailed);
            }
            match server.state {
                ServerState::Ready => return Ok(server),
                ServerState::Failed(cause) => return Err(cause),
                _ if now.saturating_sub(server.since) > READY_SECONDS => {
                    server.end(ServerState::Failed(Cause::StartFailed)).await;
                    return Err(Cause::StartFailed);
                }
                _ => tokio::time::sleep(Duration::from_millis(200)).await,
            }
        }
    }

    /// `false` when no such server is on this node.
    pub async fn stop(&mut self, id: Uuid) -> bool {
        if self.automatic == Some(id) {
            self.automatic = None;
        }
        let Some(mut server) = self.map.remove(&id) else {
            return false;
        };
        if let Some(publication) = &self.publication {
            publication.server(id, None);
        }
        if let Some((mut running, _)) = server.running.take() {
            server::stop(&mut running).await;
        }
        true
    }

    pub async fn cycle(&mut self, now: u64, temporary: impl Fn(Uuid) -> std::path::PathBuf) {
        if self.map.is_empty()
            && let Some(publication) = &self.publication
        {
            publication.retry();
        }
        for (id, server) in &mut self.map {
            let bytes = folders::bytes_below(&temporary(*id));
            server.cycle(now, bytes).await;
            if let Some(publication) = &self.publication {
                publication.server(*id, address_server(*id, server));
            }
        }
    }

    /// The port of server `id` when its tree listens on that port and on loopback only (Section 9): the check of
    /// the listener right before a probe sends the server key. A table that does not read is read once more.
    pub async fn owned_port(&mut self, id: Uuid) -> Option<u16> {
        let server = self.map.get_mut(&id)?;
        let (running, port) = server.running.as_mut()?;
        let port = *port;
        let (verdict, listens) = match inspect(running, port).await {
            Ok(answer) => answer,
            Err(silent) => {
                if let Silent::Unread(error) = silent {
                    crate::report::model_sockets_unread(server.runtime, &error);
                }
                verdict_of(running, port).await
            }
        };
        if verdict != Verdict::Loopback || !listens {
            crate::report::model_server_refused(server.runtime, port);
        }
        if let Some(publication) = &self.publication {
            publication.server(id, address_server(id, server));
        }
        (verdict == Verdict::Loopback && listens).then_some(port)
    }

    pub async fn stop_all(&mut self) {
        let ids: Vec<Uuid> = self.map.keys().copied().collect();
        for id in ids {
            self.stop(id).await;
        }
        self.clear_publication();
    }
}

fn address_server(id: Uuid, server: &Server) -> Option<address::Server> {
    if server.state != ServerState::Ready {
        return None;
    }
    let (running, port) = server.running.as_ref()?;
    let mut entry = address::Server::verified(id, server.runtime, *port, running)?;
    entry.release.clone_from(&server.release.version);
    server
        .release
        .backend
        .as_str()
        .clone_into(&mut entry.backend);
    Some(entry)
}
