use std::{
    fs,
    net::{Ipv4Addr, SocketAddr},
    os::unix::fs::{FileTypeExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
    time::Duration,
};

use anyhow::{Context as _, Result, bail};
use ironrdp_server::{
    Credentials, DesktopSize, DisplayContext, RdpServer, RdpServerDisplay, RdpServerDisplayUpdates,
    ServerError, ServerErrorExt, ServerResult,
};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::{TcpListener, UnixListener},
    sync::{oneshot, watch},
};
use tokio_rustls::{TlsAcceptor, rustls};
use zeroize::Zeroizing;

use crate::{
    capture::{Capture, Desktop},
    input::Input,
    permissions,
};

const PORT: u16 = 3389;
const START_LIMIT: Duration = Duration::from_secs(5);
const PERMISSION_INTERVAL: Duration = Duration::from_secs(1);
/// The longest a client may take from its connection to its first screen. The host serves one
/// client at a time, so a client that stops in the handshake must not hold it.
const HANDSHAKE_LIMIT: Duration = Duration::from_secs(30);

pub struct Identity {
    pub username: String,
    pub password: Zeroizing<String>,
    pub certificate: Vec<u8>,
    pub private_key: Zeroizing<Vec<u8>>,
    pub public_key: Vec<u8>,
}

pub struct Host {
    stop: Option<oneshot::Sender<()>>,
    shown: watch::Receiver<bool>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Host {
    /// Start the loopback listener and the dedicated, private Link socket.
    ///
    /// # Errors
    /// The listener or socket cannot be bound, the identity is unusable, or permission is absent.
    pub fn start(path: PathBuf, identity: Identity) -> Result<Self> {
        let (stop, stopped) = oneshot::channel();
        let (ready, bound) = mpsc::sync_channel(1);
        let (showing, shown) = watch::channel(false);
        let started = Started {
            ready: Some(ready),
            showing,
        };
        let thread = thread::Builder::new()
            .name("anima-rdp-host".into())
            .spawn(move || worker(path, identity, stopped, started))?;
        let host = Self {
            stop: Some(stop),
            shown,
            thread: Some(thread),
        };
        bound.recv_timeout(START_LIMIT)??;
        Ok(host)
    }

    #[must_use]
    pub fn running(&self) -> bool {
        self.thread
            .as_ref()
            .is_some_and(|thread| !thread.is_finished())
    }

    /// Whether a remote client sees this desktop now (MRDP-005).
    #[must_use]
    pub fn in_session(&self) -> bool {
        self.running() && *self.shown.borrow()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

type StartReport = mpsc::SyncSender<std::io::Result<()>>;

/// What the worker reports: that it bound its sockets, and whether a client sees the desktop.
struct Started {
    ready: Option<StartReport>,
    showing: watch::Sender<bool>,
}

fn worker(path: PathBuf, identity: Identity, stop: oneshot::Receiver<()>, mut started: Started) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    if let Err(error) =
        runtime.and_then(|runtime| runtime.block_on(serve(path, identity, stop, &mut started)))
        && let Some(ready) = started.ready
    {
        let _ = ready.try_send(Err(error));
    }
}

async fn serve(
    path: PathBuf,
    identity: Identity,
    stop: oneshot::Receiver<()>,
    started: &mut Started,
) -> std::io::Result<()> {
    let host = Bound::start(path, identity, started.showing.clone()).await?;
    if let Some(ready) = started.ready.take() {
        let _ = ready.try_send(Ok(()));
    }
    Box::pin(host.run(stop)).await
}

struct Bound {
    tcp: TcpListener,
    unix: UnixListener,
    path: PathBuf,
    address: SocketAddr,
    identity: Identity,
    tls: TlsAcceptor,
    showing: Arc<watch::Sender<bool>>,
}

impl Bound {
    async fn start(
        path: PathBuf,
        identity: Identity,
        showing: watch::Sender<bool>,
    ) -> std::io::Result<Self> {
        Desktop::main().map_err(std::io::Error::other)?;
        let tls = tls(&identity).map_err(std::io::Error::other)?;
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, PORT));
        let tcp = TcpListener::bind(address).await?;
        let unix = bind_socket(&path).await?;
        Ok(Self {
            tcp,
            unix,
            path,
            address,
            identity,
            tls,
            showing: Arc::new(showing),
        })
    }

    async fn run(self, mut stopped: oneshot::Receiver<()>) -> std::io::Result<()> {
        let mut tick = tokio::time::interval(PERMISSION_INTERVAL);
        loop {
            tokio::select! {
                biased;
                _ = &mut stopped => return Ok(()),
                () = permission_lost(&mut tick) => return Ok(()),
                accepted = self.unix.accept() => {
                    let (stream, _) = accepted?;
                    if self.session(stream, &mut stopped, &mut tick).await {
                        return Ok(());
                    }
                }
                accepted = self.tcp.accept() => {
                    let (stream, _) = accepted?;
                    if self.session(stream, &mut stopped, &mut tick).await {
                        return Ok(());
                    }
                }
            }
        }
    }

    async fn session<S>(
        &self,
        stream: S,
        stopped: &mut oneshot::Receiver<()>,
        tick: &mut tokio::time::Interval,
    ) -> bool
    where
        S: AsyncRead + AsyncWrite + Send + Sync + Unpin,
    {
        let Ok(desktop) = Desktop::main() else {
            return true;
        };
        let mut server = RdpServer::builder()
            .with_addr(self.address)
            .with_hybrid(self.tls.clone(), self.identity.public_key.clone())
            .with_input_handler(Input::new(desktop))
            .with_display_handler(Display {
                desktop,
                showing: Arc::clone(&self.showing),
            })
            .build();
        server.set_credentials(Some(Credentials {
            username: self.identity.username.clone(),
            password: self.identity.password.to_string(),
            domain: None,
        }));
        let ended = tokio::select! {
            biased;
            _ = stopped => true,
            () = permission_lost(tick) => true,
            () = connection(&mut server, stream, &self.showing, HANDSHAKE_LIMIT) => false,
        };
        self.showing.send_replace(false);
        ended
    }
}

impl Drop for Bound {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Serves one client, and drops it when it does not get the screen within `limit`.
async fn connection<S>(
    server: &mut RdpServer,
    stream: S,
    showing: &watch::Sender<bool>,
    limit: Duration,
) where
    S: AsyncRead + AsyncWrite + Send + Sync + Unpin,
{
    let mut shown = showing.subscribe();
    let mut run = Box::pin(server.run_connection(stream));
    tokio::select! {
        _ = &mut run => {}
        _ = shown.wait_for(|shown| *shown) => {
            let _ = run.await;
        }
        () = tokio::time::sleep(limit) => {}
    }
}

async fn permission_lost(interval: &mut tokio::time::Interval) {
    loop {
        interval.tick().await;
        let found = permissions();
        if !found.screen || !found.input {
            return;
        }
    }
}

/// The screen of one session; it reports when the client starts to see it.
struct Display {
    desktop: Desktop,
    showing: Arc<watch::Sender<bool>>,
}

#[async_trait::async_trait]
impl RdpServerDisplay for Display {
    async fn size(&mut self) -> DesktopSize {
        self.desktop.size
    }

    async fn updates(
        &mut self,
        _context: DisplayContext,
    ) -> ServerResult<Box<dyn RdpServerDisplayUpdates>> {
        let desktop = self.desktop;
        let capture = tokio::task::spawn_blocking(move || Capture::start(desktop))
            .await
            .map_err(|_| ServerError::channel("screen capture did not start"))?
            .map_err(|_| ServerError::channel("screen capture did not start"))?;
        self.showing.send_replace(true);
        Ok(Box::new(capture))
    }
}

async fn bind_socket(path: &Path) -> std::io::Result<UnixListener> {
    if let Ok(metadata) = fs::symlink_metadata(path) {
        if !metadata.file_type().is_socket() {
            return Err(std::io::Error::other("the RDP socket path is occupied"));
        }
        match tokio::time::timeout(
            Duration::from_millis(250),
            tokio::net::UnixStream::connect(path),
        )
        .await
        {
            Ok(Err(error)) if error.kind() == std::io::ErrorKind::ConnectionRefused => {
                fs::remove_file(path)?;
            }
            _ => return Err(std::io::Error::other("the RDP socket is in use")),
        }
    }
    let listener = UnixListener::bind(path)?;
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o600)) {
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(listener)
}

fn tls(identity: &Identity) -> Result<TlsAcceptor> {
    if identity.password.is_empty() || identity.username.is_empty() {
        bail!("RDP requires a dedicated credential");
    }
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()?
    .with_no_client_auth()
    .with_single_cert(
        vec![rustls::pki_types::CertificateDer::from(
            identity.certificate.clone(),
        )],
        rustls::pki_types::PrivateKeyDer::try_from(identity.private_key.to_vec())
            .map_err(anyhow::Error::msg)
            .context("invalid RDP private key")?,
    )?;
    Ok(TlsAcceptor::from(Arc::new(config)))
}

#[cfg(test)]
mod tests {
    use super::{bind_socket, connection};
    use ironrdp_server::RdpServer;
    use std::time::Duration;
    use std::{
        fs,
        os::unix::fs::PermissionsExt,
        path::PathBuf,
        sync::atomic::{AtomicU32, Ordering},
    };
    use tokio::{
        io::{AsyncReadExt as _, AsyncWriteExt as _},
        sync::watch,
    };

    /// A short, fresh socket path: a Unix socket path holds at most 104 bytes on macOS.
    fn socket_path() -> PathBuf {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let folder = PathBuf::from(format!(
            "/tmp/anima-rdp-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir(&folder).expect("make the socket folder");
        folder.join("rdp.sock")
    }

    fn server() -> RdpServer {
        RdpServer::builder()
            .with_addr(([127, 0, 0, 1], 0))
            .with_no_security()
            .with_no_input()
            .with_no_display()
            .build()
    }

    #[tokio::test]
    async fn mrdp_a_silent_client_does_not_hold_the_host_from_the_next_client() {
        let mut server = server();
        let (showing, _) = watch::channel(false);
        let limit = Duration::from_millis(200);
        let bound = Duration::from_secs(5);

        let (_silent_client, silent) = tokio::io::duplex(4096);
        let first = connection(&mut server, silent, &showing, limit);
        assert!(
            tokio::time::timeout(bound, first).await.is_ok(),
            "a client that sends nothing still holds the host"
        );

        // The next client asks for a standard RDP connection and must get the X.224 confirm.
        let (mut next_client, next) = tokio::io::duplex(4096);
        let request = [3, 0, 0, 19, 14, 0xe0, 0, 0, 0, 0, 0, 1, 0, 8, 0, 0, 0, 0, 0];
        next_client
            .write_all(&request)
            .await
            .expect("the next client writes");
        let mut reply = [0; 4];
        let answered = tokio::time::timeout(bound, async {
            tokio::select! {
                () = connection(&mut server, next, &showing, Duration::from_secs(60)) => None,
                read = next_client.read_exact(&mut reply) => Some(read.is_ok()),
            }
        })
        .await;
        assert_eq!(
            answered,
            Ok(Some(true)),
            "the next client got no answer after the silent one"
        );
        assert_eq!(reply[0], 3, "the answer is not a TPKT");
    }

    #[tokio::test]
    async fn mrdp_the_socket_is_private_to_the_user() {
        let path = socket_path();
        let _listener = bind_socket(&path).await.expect("bind");
        let mode = fs::metadata(&path).expect("socket").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        let _ = fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[tokio::test]
    async fn mrdp_a_socket_that_a_live_host_holds_is_refused() {
        let path = socket_path();
        let _live = bind_socket(&path).await.expect("first bind");
        assert!(bind_socket(&path).await.is_err());
        assert!(path.exists(), "the live socket was removed");
        let _ = fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[tokio::test]
    async fn mrdp_a_stale_socket_is_replaced() {
        let path = socket_path();
        drop(std::os::unix::net::UnixListener::bind(&path).expect("stale socket"));
        assert!(
            path.exists(),
            "the stale socket file must remain for this test"
        );
        let listener = bind_socket(&path).await.expect("replace the stale socket");
        let client = tokio::net::UnixStream::connect(&path).await;
        assert!(client.is_ok(), "the new socket does not accept");
        drop(listener);
        let _ = fs::remove_dir_all(path.parent().expect("folder"));
    }

    #[tokio::test]
    async fn mrdp_a_path_that_is_not_a_socket_is_left_alone() {
        let path = socket_path();
        fs::write(&path, b"keep").expect("plain file");
        assert!(bind_socket(&path).await.is_err());
        assert_eq!(fs::read(&path).expect("file"), b"keep");
        let _ = fs::remove_dir_all(path.parent().expect("folder"));
    }
}
