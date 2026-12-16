//! A dropped load closes the control stream and aborts all its RPC relays.
use super::{Lease, NAME, PING, PROBE, Peer};
use std::{
    net::Ipv4Addr,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::{JoinHandle, JoinSet},
    time::timeout,
};
use tokio_rustls::{TlsConnector, client::TlsStream};

type Stream = TlsStream<TcpStream>;

struct Target {
    peer: Peer,
    lease: Lease,
    tls: TlsConnector,
}
pub(super) struct Probe {
    target: Arc<Target>,
    control: Stream,
    pub capacity: u64,
    pub rtt: Duration,
    pub transfer: Duration,
}
pub(super) struct Session {
    pub peer: uuid::Uuid,
    pub port: u16,
    relay: JoinHandle<()>,
    drain: Arc<AtomicBool>,
}
impl Drop for Session {
    fn drop(&mut self) {
        self.relay.abort();
    }
}
impl Session {
    pub fn lost(&self) -> bool {
        self.relay.is_finished()
    }
    pub fn draining(&self) -> bool {
        self.drain.load(Ordering::Acquire)
    }
}
impl Target {
    async fn open(&self, code: u8) -> Option<Stream> {
        if !self.peer.live(&self.lease) {
            return None;
        }
        let endpoint = if self.peer.config.peer.is_nil() {
            let addr = self.lease.endpoint?;
            if !addr.ip().is_private() || addr.port() < 1024 {
                return None;
            }
            addr
        } else {
            self.peer.config.endpoint
        };
        // The coordinator may receive a fresh lease first. Allow the worker
        // one renewal to bind its TLS listener. Never retry a failed handshake.
        let socket = loop {
            match TcpStream::connect(endpoint).await {
                Ok(socket) => break socket,
                Err(error)
                    if code == b'C'
                        && error.kind() == std::io::ErrorKind::ConnectionRefused
                        && self.peer.live(&self.lease) =>
                {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
                Err(_) => return None,
            }
        };
        socket.set_nodelay(true).ok()?;
        let mut stream = self.tls.connect(NAME.try_into().ok()?, socket).await.ok()?;
        stream.write_u8(code).await.ok()?;
        stream.flush().await.ok()?;
        Some(stream)
    }

    async fn forward(&self, mut socket: TcpStream) -> Option<()> {
        socket.set_nodelay(true).ok()?;
        let mut tls = timeout(Duration::from_secs(5), self.open(b'R'))
            .await
            .ok()??;
        tokio::io::copy_bidirectional_with_sizes(&mut socket, &mut tls, 131_072, 131_072)
            .await
            .ok()?;
        Some(())
    }
}

async fn echo(stream: &mut Stream, size: usize) -> Option<Duration> {
    let mut buf = vec![0; size];
    let start = Instant::now();
    stream.write_all(&buf).await.ok()?;
    stream.flush().await.ok()?;
    stream.read_exact(&mut buf).await.ok()?;
    Some(start.elapsed())
}

impl Probe {
    pub async fn connect(peer: Peer) -> Option<Self> {
        let lease = peer.lease()?;
        let tls = peer.id.client(&lease).ok()?;
        let target = Arc::new(Target { peer, lease, tls });
        let mut control = target.open(b'C').await?;
        let rtt = echo(&mut control, PING).await?;
        let transfer = echo(&mut control, PROBE).await?;
        let capacity = control
            .read_u64()
            .await
            .ok()?
            .min(target.peer.config.max_bytes);
        tracing::info!(
            capacity,
            rtt_us = rtt.as_micros(),
            round_trip_mib_ms = transfer.as_millis(),
            "Measured model peer"
        );
        Some(Self {
            target,
            control,
            capacity,
            rtt,
            transfer,
        })
    }
    pub async fn reserve(mut self, bytes: u64) -> Option<Session> {
        if bytes > self.capacity || !self.target.peer.live(&self.target.lease) {
            return None;
        }
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.ok()?;
        let port = listener.local_addr().ok()?.port();
        self.control.write_u64(bytes).await.ok()?;
        self.control.flush().await.ok()?;
        if self.control.read_u8().await.ok()? != 1 {
            return None;
        }
        let drain = Arc::new(AtomicBool::new(false));
        let peer = self.target.lease.peer;
        let relay = tokio::spawn(self.run(listener, drain.clone()));
        Some(Session {
            peer,
            port,
            relay,
            drain,
        })
    }

    async fn ack(&mut self) -> Option<()> {
        timeout(Duration::from_secs(4), async {
            self.control.write_u8(1).await?;
            self.control.flush().await
        })
        .await
        .ok()?
        .ok()
    }
    async fn run(mut self, listener: TcpListener, drain: Arc<AtomicBool>) {
        let mut tasks = JoinSet::new();
        let mut last = Instant::now();
        let mut ticks = tokio::time::interval(Duration::from_secs(1));
        loop {
            tokio::select! {
                _=ticks.tick()=>{
                    if last.elapsed()>Duration::from_secs(12)|| !self.target.peer.live(&self.target.lease){return;}
                }
                pulse=self.control.read_u8()=>match pulse{
                    Ok(n @ (1|2))=>{
                        last=Instant::now();
                        drain.store(n==2,Ordering::Release);
                        if self.ack().await.is_none(){return;}
                    }
                    _=>return,
                },
                _=tasks.join_next(), if !tasks.is_empty()=>{}
                next=listener.accept(),if tasks.len()<24=>{
                    let Ok((socket,_))=next else{return;};
                    let target=self.target.clone();
                    tasks.spawn(async move{target.forward(socket).await});
                }
            }
        }
    }
}
