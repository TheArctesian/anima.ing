//! A single control stream owns one loopback-only worker and every forwarding task.
use super::{Binary, GIB, Lease, PING, PROBE, Peer};
use crate::model::{
    folders,
    server::{self, Launch, Running},
    supervise,
};
use daemon_core::model_work::{folders::Folders, loopback::Verdict};
use std::{io, net::Ipv4Addr, path::PathBuf, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinSet,
    time::timeout,
};
use tokio_rustls::{TlsAcceptor, server::TlsStream};
use uuid::Uuid;

type Dirs = (Folders, PathBuf);
type Stream = TlsStream<TcpStream>;
const SHORT: Duration = Duration::from_secs(5);

use super::super::Shared;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

struct Lending(Arc<AtomicBool>);
impl Lending {
    fn acquire(shared: &Shared) -> Option<Self> {
        let state = shared.loads.try_lock().ok()?;
        if !state.copies.is_empty() || state.lending.swap(true, Ordering::AcqRel) {
            return None;
        }
        Some(Self(state.lending.clone()))
    }
}
impl Drop for Lending {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub(super) async fn serve(peer: Peer, dirs: Dirs, loads: Arc<Shared>) {
    loop {
        if let Some(lease) = peer.lease()
            && let Ok(tls) = peer.id.server(&lease)
            && let Ok(listener) = TcpListener::bind(peer.config.endpoint).await
        {
            while peer.live(&lease) {
                let Ok(Ok((socket, _))) = timeout(SHORT, listener.accept()).await else {
                    continue;
                };
                if let Ok(Ok(control)) = timeout(SHORT, accept(socket, &tls, b'C')).await
                    && let Some(_reservation) = Lending::acquire(&loads)
                {
                    let _ = session((&peer, &lease), (&listener, &tls), control, &dirs).await;
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn accept(socket: TcpStream, tls: &TlsAcceptor, code: u8) -> io::Result<Stream> {
    socket.set_nodelay(true)?;
    let mut stream = tls.accept(socket).await?;
    if stream.read_u8().await? != code {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(stream)
}

async fn negotiate(stream: &mut Stream, peer: &Peer, lease: &Lease) -> Option<u64> {
    let (total, free) = memory().await?;
    let cap = peer
        .config
        .max_bytes
        .min(total / 100 * u64::from(lease.share))
        .min(free.saturating_sub(2 * GIB));
    for n in [PING, PROBE] {
        let mut bytes = vec![0; n];
        stream.read_exact(&mut bytes).await.ok()?;
        stream.write_all(&bytes).await.ok()?;
        stream.flush().await.ok()?;
    }
    stream.write_u64(cap).await.ok()?;
    stream.flush().await.ok()?;
    let requested = stream.read_u64().await.ok()?;
    (requested >= GIB && requested <= cap).then_some(requested)
}

async fn session(
    (peer, lease): (&Peer, &Lease),
    (listener, tls): (&TcpListener, &TlsAcceptor),
    mut control: Stream,
    dirs: &Dirs,
) -> Option<()> {
    let bytes = timeout(
        Duration::from_secs(15),
        negotiate(&mut control, peer, lease),
    )
    .await
    .ok()??;
    let (mut running, port, _dir) = authorized_worker(peer, lease, dirs).await?;
    confirm(&mut control, bytes).await.ok()?;
    route(
        (peer, lease),
        (listener, tls),
        control,
        (port, &mut running),
    )
    .await;
    server::stop(&mut running).await;
    Some(())
}

async fn confirm(control: &mut Stream, bytes: u64) -> io::Result<()> {
    tracing::info!(reserved_bytes = bytes, "Serving pooled layers");
    control.write_u8(1).await?;
    control.flush().await
}

async fn route(
    access: (&Peer, &Lease),
    (listener, tls): (&TcpListener, &TlsAcceptor),
    control: Stream,
    (port, running): (u16, &mut Running),
) {
    tokio::select! {
        _=monitor(access,running,port,control)=>{},
        _=relay(listener,tls,port)=>{},
    }
}

async fn authorized_worker(
    peer: &Peer,
    lease: &Lease,
    dirs: &Dirs,
) -> Option<(Running, u16, tempfile::TempDir)> {
    if !peer.live(lease) {
        return None;
    }
    let binary = peer.config.worker.clone()?;
    let port = server::free_port(server::PORTS)?;
    let (running, dir) = timeout(Duration::from_secs(20), start(binary, port, dirs))
        .await
        .ok()??;
    if !peer.live(lease) {
        return None;
    }
    Some((running, port, dir))
}

async fn monitor(
    (peer, lease): (&Peer, &Lease),
    running: &mut Running,
    port: u16,
    mut control: Stream,
) -> Option<()> {
    let mut pulse = tokio::time::interval(Duration::from_secs(3));
    loop {
        tokio::select! {
            _=control.read_u8()=>return None,
            _=pulse.tick()=>{}
        }
        if !peer.live(lease)
            || supervise::verdict_of(running, port).await != (Verdict::Loopback, true)
        {
            return None;
        }
        let (_, free) = memory().await?;
        if free < GIB / 2 {
            return None;
        }
        let ack = timeout(SHORT, async {
            control.write_u8(if free < GIB { 2 } else { 1 }).await?;
            control.flush().await?;
            control.read_u8().await
        })
        .await
        .ok()?
        .ok()?;
        if ack != 1 {
            return None;
        }
    }
}

async fn relay(listener: &TcpListener, tls: &TlsAcceptor, port: u16) -> Option<()> {
    let mut tasks = JoinSet::new();
    loop {
        tokio::select! {
            _=tasks.join_next(),if !tasks.is_empty()=>{}
            conn=listener.accept(),if tasks.len()<24=>{
                let (socket,_)=conn.ok()?;
                tasks.spawn(forward(socket,tls.clone(),port));
            }
        }
    }
}

async fn forward(socket: TcpStream, tls: TlsAcceptor, port: u16) -> Option<()> {
    let mut stream = timeout(SHORT, accept(socket, &tls, b'R'))
        .await
        .ok()?
        .ok()?;
    let mut raw = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await.ok()?;
    raw.set_nodelay(true).ok()?;
    tokio::io::copy_bidirectional_with_sizes(&mut stream, &mut raw, 131_072, 131_072)
        .await
        .ok()?;
    Some(())
}

pub(super) const DIGEST: &str = if cfg!(target_os = "macos") {
    "49328546e556f1e8700ef3b3434524ac5d3ae05dbbfde288bd4616c1ddc79a3e"
} else {
    "7f8f4a788f8c2fee8d2ead139d1a0d97e2336051dff0115f2847229da1dbb156"
};

pub(super) fn verified(bin: &Binary) -> Option<()> {
    use sha2::{Digest, Sha256};
    use std::io::Read as _;
    if bin.sha256 != DIGEST
        || !bin.path.is_absolute()
        || !bin.path.symlink_metadata().ok()?.is_file()
    {
        return None;
    }
    let file = std::fs::File::open(&bin.path).ok()?;
    let mut hash = Sha256::new();

    let mut src = file.take(64 << 20);
    let mut bytes = vec![0; 65536];
    loop {
        let n = src.read(&mut bytes).ok()?;
        if n == 0 {
            break;
        }
        hash.update(bytes.get(..n)?);
    }
    if src.limit() == 0 {
        return None;
    }
    (crate::model::fetch::hex(&hash.finalize()) == bin.sha256).then_some(())
}

async fn start(bin: Binary, port: u16, dirs: &Dirs) -> Option<(Running, tempfile::TempDir)> {
    let path = bin.path.clone();
    tokio::task::spawn_blocking(move || verified(&bin))
        .await
        .ok()??;
    folders::private_below(&dirs.0.state, std::path::Path::new("servers")).ok()?;
    let dir = tempfile::Builder::new()
        .prefix("pool-")
        .tempdir_in(dirs.0.state.join("servers"))
        .ok()?;
    let place = dir.path().to_owned();
    let device = if cfg!(target_os = "macos") {
        "MTL0"
    } else {
        "CUDA0"
    };
    let launch = Launch {
        program: path,
        arguments: vec![
            "--host".into(),
            "127.0.0.1".into(),
            "--port".into(),
            port.to_string(),
            "--device".into(),
            device.into(),
        ],
        environment: vec![
            ("HOME".into(), place.to_str()?.into()),
            ("PATH".into(), "/usr/bin:/bin".into()),
        ],
        state: dirs.0.state.clone(),
        temporary: place.join("tmp"),
        ring: place.join("worker.log"),
        key: zeroize::Zeroizing::new(Uuid::now_v7().to_string()),
        place,
        server: Uuid::now_v7(),
        launcher: dirs.1.clone(),
    };
    let mut running = server::spawn(&launch).await.ok()?;
    loop {
        match supervise::verdict_of(&mut running, port).await {
            (Verdict::Loopback, true) => return Some((running, dir)),
            (Verdict::Loopback, false) if running.child.try_wait().ok()?.is_none() => {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            _ => return None,
        }
    }
}

use super::pressure::memory;
