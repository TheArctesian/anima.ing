//! The way in for every connection (NET-002, SEC-001): the peer is checked against the
//! permitted networks at TCP accept, before any TLS work, and a refused peer is closed at once.
//! Caps in total and per peer bound connections and handshakes; deadlines bound the handshake,
//! every request head (including the wait for the next request on a kept-alive connection),
//! every request body, every answer and every stalled write.
//!
//! The accept loop never waits on a client: each connection runs in its own task. On the stop
//! signal the loop stops accepting, asks every connection to finish its request and close,
//! waits at most the drain limit, then aborts what is left (R-040).

mod own_daemon;

use std::{convert::Infallible, io, net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    Router,
    extract::ConnectInfo,
    http::{HeaderName, HeaderValue, StatusCode},
    response::{IntoResponse as _, Response},
};
use hyper::{body::Incoming, server::conn::http1, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::{TcpListener, TcpStream},
    sync::watch,
    task::JoinSet,
};
use tokio_rustls::TlsAcceptor;
use tower::ServiceExt as _;

use super::{
    link::{FromLink, LinkSocket},
    slots::{Slot, Slots},
    timed::{Holding, timed_body},
};
use crate::fleet::access::{
    layer::{CONNECTION, Edge, Verdict},
    networks,
};

/// The caps and deadlines of the way in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Limits {
    /// Connections open at once, upgraded ones included.
    pub connections: usize,
    pub connections_per_peer: usize,
    pub handshakes_per_peer: usize,
    /// A TLS handshake that takes longer is dropped.
    pub handshake_time: Duration,
    /// A request head that takes longer, counted from the end of the last answer or the
    /// handshake, closes the connection; so does an idle kept-alive connection. Each answer
    /// names it in `Keep-Alive`.
    pub header_time: Duration,
    /// A request body must arrive whole within this, from its head.
    pub body_time: Duration,
    /// A route that has not answered within this gets 503 in its place.
    pub answer_time: Duration,
    /// The two times above for a request to a cloud model: a prompt can hold images, and a model
    /// can think for minutes before it answers (MGW-006).
    pub model_times: (Duration, Duration),
    /// A write that makes no progress for this closes the connection.
    pub write_stall: Duration,
}

/// The limits the hub serves with.
pub(super) const SERVED: Limits = Limits {
    connections: 1024,
    connections_per_peer: 64,
    handshakes_per_peer: 8,
    handshake_time: Duration::from_secs(5),
    header_time: Duration::from_secs(10),
    body_time: Duration::from_secs(30),
    answer_time: Duration::from_mins(1),
    model_times: (Duration::from_secs(70), Duration::from_mins(22)),
    write_stall: Duration::from_secs(30),
};

impl Limits {
    /// The body time and the answer time of a request to `path`.
    fn times(&self, path: &str) -> (Duration, Duration) {
        if path.starts_with(MODEL_ROUTES) {
            self.model_times
        } else {
            (self.body_time, self.answer_time)
        }
    }
}

/// After an accept error other than a reset connection (for example too many open files).
const ACCEPT_PAUSE: Duration = Duration::from_secs(1);

/// The start of every route that carries a request for a cloud model (MGW-001).
const MODEL_ROUTES: &str = "/gateway/v1/";

/// What every connection is served with.
pub(super) struct Serving {
    router: Router,
    /// `router` with only the routes of K8, for the hub's own daemon (HMD-071).
    own_daemon_router: Router,
    edge: Edge,
    tls: Option<TlsAcceptor>,
    limits: Limits,
    connections: Arc<Slots>,
    /// The places of the link's devices, apart from `connections`: clients of the listener
    /// cannot take them.
    link_connections: Arc<Slots>,
    handshakes: Arc<Slots>,
    /// Set once serving stops: open connections finish their request and close.
    stopping: watch::Sender<bool>,
}

impl Serving {
    pub(super) fn new(
        router: Router,
        edge: Edge,
        tls: Option<TlsAcceptor>,
        limits: Limits,
    ) -> Arc<Self> {
        Arc::new(Self {
            own_daemon_router: own_daemon::daemon_routes_only(router.clone()),
            router,
            edge,
            tls,
            limits,
            connections: Slots::new(limits.connections, limits.connections_per_peer),
            link_connections: Slots::new(limits.connections, limits.connections_per_peer),
            handshakes: Slots::new(limits.connections, limits.handshakes_per_peer),
            stopping: watch::Sender::new(false),
        })
    }

    /// The work of serving `stream` from `peer`, or `None` when the caps leave no place for
    /// it; then `stream` is dropped, which closes it.
    pub(super) fn admit(
        self: &Arc<Self>,
        stream: TcpStream,
        peer: SocketAddr,
    ) -> Option<impl Future<Output = ()> + Send + 'static> {
        let peer = SocketAddr::new(networks::canonical(peer.ip()), peer.port());
        let slot = self.connections.take(peer.ip())?;
        let serving = Arc::clone(self);
        Some(async move { serving.connection(stream, peer, slot).await })
    }

    /// The work of serving `stream` from the link's socket: its peer is the device the link
    /// names in the header, which must arrive within the handshake time. A connection that
    /// names no device of the link is closed and written to the event log (NET-002). Until it
    /// is named it holds no place: only the hub's own user can open the socket, and the
    /// handshake time bounds it. A device whose places are all taken is closed with no answer,
    /// as a client of the listener is.
    pub(super) fn admit_link(
        self: &Arc<Self>,
        incoming: FromLink,
    ) -> impl Future<Output = ()> + Send + 'static {
        let serving = Arc::clone(self);
        async move {
            let named = tokio::time::timeout(serving.limits.handshake_time, incoming.named());
            // A connection that is not named is dropped, and so closed, by here.
            let Ok(Some((stream, peer))) = named.await else {
                return serving.edge.write(serving.edge.unnamed()).await;
            };
            let Some(slot) = serving.link_connections.take(peer.ip()) else {
                return;
            };
            if let Some(stream) = serving.permitted(stream, peer).await {
                let stall = serving.limits.write_stall;
                serving.http(Holding::new(stream, slot, stall), peer).await;
            }
        }
    }

    /// `stream` when the edge lets `peer` connect. A refused connection is closed first and
    /// then written to the event log, so a slow write never keeps it open.
    async fn permitted<S>(&self, stream: S, peer: SocketAddr) -> Option<S> {
        match self.edge.verdict(peer.ip(), CONNECTION).await {
            Verdict::Permitted => return Some(stream),
            Verdict::Refused(written) => {
                drop(stream);
                self.edge.write(written).await;
            }
            Verdict::Unavailable(error) => self.edge.unavailable(&error),
        }
        None
    }

    async fn connection(&self, stream: TcpStream, peer: SocketAddr, slot: Slot) {
        // A display frame ends with a small `sync`; Nagle would hold it for one round trip.
        // The option fails only on a connection that is already broken, which is closed.
        if stream.set_nodelay(true).is_err() {
            return;
        }
        let stream = if from_here(&stream, peer) {
            stream
        } else if let Some(stream) = self.permitted(stream, peer).await {
            stream
        } else {
            return;
        };
        let stall = self.limits.write_stall;
        let Some(acceptor) = &self.tls else {
            return self.http(Holding::new(stream, slot, stall), peer).await;
        };
        let Some(handshake) = self.handshakes.take(peer.ip()) else {
            return;
        };
        let accepted = tokio::time::timeout(self.limits.handshake_time, acceptor.accept(stream));
        // Failed handshakes are not logged: a scan would fill the log.
        let Ok(Ok(tls)) = accepted.await else {
            return;
        };
        drop(handshake);
        self.http(Holding::new(tls, slot, stall), peer).await;
    }

    /// Serves HTTP/1 on `io` with each request's peer as `ConnectInfo<SocketAddr>`, until the
    /// client closes, a deadline passes, the connection is upgraded or serving stops. A
    /// client's protocol errors are not logged, as with handshakes.
    async fn http<T>(&self, io: Holding<T>, peer: SocketAddr)
    where
        T: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        self.http_with(self.router.clone(), io, peer).await;
    }

    /// As [`Self::http`], with `router` in place of the router of the hub.
    async fn http_with<T>(&self, router: Router, io: Holding<T>, peer: SocketAddr)
    where
        T: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let limits = self.limits;
        let idle = idle_limit(limits.header_time);
        let service = service_fn(move |mut request: hyper::Request<Incoming>| {
            request.extensions_mut().insert(ConnectInfo(peer));
            let (body_time, answer_time) = limits.times(request.uri().path());
            let request = request.map(|body| timed_body(body, body_time));
            let answer = tokio::time::timeout(answer_time, router.clone().oneshot(request));
            let idle = idle.clone();
            async move {
                let Ok(mut answer) = answer.await.unwrap_or_else(|_| Ok(late()));
                answer.headers_mut().insert(KEEP_ALIVE, idle);
                Ok::<_, Infallible>(answer)
            }
        });
        let connection = http1::Builder::new()
            .timer(TokioTimer::new())
            .header_read_timeout(limits.header_time)
            .serve_connection(TokioIo::new(io), service)
            .with_upgrades();
        tokio::pin!(connection);
        let mut stopping = self.stopping.subscribe();
        tokio::select! {
            _closed = connection.as_mut() => return,
            _stop = stopping.wait_for(|stop| *stop) => {}
        }
        connection.as_mut().graceful_shutdown();
        let _closed = connection.await;
    }
}

/// The answer in place of one that missed [`Limits::answer_time`].
fn late() -> Response {
    StatusCode::SERVICE_UNAVAILABLE.into_response()
}

const KEEP_ALIVE: HeaderName = HeaderName::from_static("keep-alive");

/// Tells the client that a kept-alive connection closes after `header_time` without a request
/// (NET-004). Apple's network stack then opens a new connection about 1 s before that time:
/// without the hint it sends a `POST` on a connection that the hub closes at that moment, and
/// it does not send the request again itself.
fn idle_limit(header_time: Duration) -> HeaderValue {
    HeaderValue::from_str(&format!("timeout={}", header_time.as_secs()))
        .expect("a number of seconds is header text")
}

/// The ways in: the listener and, in the link mode, the link's socket; in the hosted mode
/// also the socket of the hub's own daemon.
pub(super) struct Ways {
    pub tcp: TcpListener,
    pub link: Option<LinkSocket>,
    pub own_daemon: Option<LinkSocket>,
}

/// The next connection to `link`, a private socket; never, when there is none.
async fn from_link(link: Option<&LinkSocket>) -> io::Result<FromLink> {
    match link {
        Some(link) => link.accept().await,
        None => std::future::pending().await,
    }
}

/// Serves every connection `ways` accept until `stop` resolves; then stops accepting and
/// drains the open connections for at most `drain_limit` before aborting the rest (R-040).
pub(super) async fn run(
    ways: Ways,
    serving: Arc<Serving>,
    stop: impl Future<Output = ()>,
    drain_limit: Duration,
) {
    let mut connections = JoinSet::new();
    tokio::pin!(stop);
    loop {
        tokio::select! {
            () = &mut stop => break,
            Some(_) = connections.join_next() => {}
            incoming = ways.tcp.accept() => match incoming {
                Ok((stream, peer)) => connections.extend(serving.admit(stream, peer)),
                Err(error) => accept_failed(&error).await,
            },
            incoming = from_link(ways.link.as_ref()) => match incoming {
                Ok(incoming) => connections.extend([serving.admit_link(incoming)]),
                Err(error) => accept_failed(&error).await,
            },
            incoming = from_link(ways.own_daemon.as_ref()) => match incoming {
                Ok(incoming) => connections.extend([serving.admit_own_daemon(incoming)]),
                Err(error) => accept_failed(&error).await,
            },
        }
    }
    drop(ways);
    serving.stopping.send_replace(true);
    drain(connections, drain_limit).await;
}

/// Waits at most `limit` for `connections` to finish; the rest are aborted when dropped.
async fn drain(mut connections: JoinSet<()>, limit: Duration) {
    let drained = async { while connections.join_next().await.is_some() {} };
    if tokio::time::timeout(limit, drained).await.is_err() {
        tracing::warn!("drain limit reached; open requests are dropped");
    }
}

/// Whether `peer` is this host's own address the connection came in on, as for the compose
/// healthcheck run inside the container: it passes the accept-time check, and the layer then
/// lets it reach `GET /health` only (unless its address is permitted). No other container or
/// proxy address passes.
fn from_here(stream: &TcpStream, peer: SocketAddr) -> bool {
    stream
        .local_addr()
        .is_ok_and(|local| networks::canonical(local.ip()) == peer.ip())
}

/// A reset connection is the client's business; anything else is logged by kind and slows
/// the loop down, as axum's own TCP listener does.
async fn accept_failed(error: &io::Error) {
    if matches!(
        error.kind(),
        io::ErrorKind::ConnectionRefused
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::ConnectionReset
    ) {
        return;
    }
    tracing::error!(domain = "access", fault = "accept", kind = %error.kind(), "accept failed");
    tokio::time::sleep(ACCEPT_PAUSE).await;
}
