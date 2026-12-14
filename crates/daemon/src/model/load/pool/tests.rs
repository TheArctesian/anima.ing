//! Exercise both TLS handshakes and real loopback forwarding, without a GPU.
use super::*;
use identity::Identity;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::timeout,
};

fn lease(id: &Identity) -> Lease {
    Lease {
        certificate: id.der.clone(),
        share: 65,
        peer: Uuid::nil(),
        endpoint: None,
    }
}

async fn fixture() -> (Peer, watch::Sender<Option<Access>>, TcpListener, Identity) {
    let server = Identity::new().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let (tx, access) = watch::channel(Some(Access {
        lease: lease(&server),
        until: Instant::now() + Duration::from_secs(20),
    }));
    let config = Config {
        peer: Uuid::now_v7(),
        worker: None,
        max_bytes: 5 * GIB,
        endpoint: listener.local_addr().unwrap().to_string().parse().unwrap(),
    };
    let peer = Peer {
        id: Arc::new(Identity::new().unwrap()),
        config,
        access,
    };
    (peer, tx, listener, server)
}

#[tokio::test]
async fn wrong_boot_identity_rejected() {
    let (peer, _tx, listener, server) = fixture().await;
    let unrelated = Identity::new().unwrap();
    let tls = server.server(&lease(&unrelated)).unwrap();
    let accept = async {
        tls.accept(listener.accept().await.unwrap().0)
            .await
            .is_err()
    };
    let (rejected, result) = tokio::join!(accept, client::Probe::connect(peer));
    assert!(rejected && result.is_none());
}

#[tokio::test]
async fn a_smaller_or_expired_grant_cannot_extend_an_active_session() {
    let (peer, tx, _listener, server) = fixture().await;
    let trusted = lease(&server);
    assert!(peer.live(&trusted));
    let mut smaller = trusted.clone();
    smaller.share -= 1;
    tx.send_replace(Some(Access {
        lease: smaller,
        until: Instant::now() + Duration::from_secs(10),
    }));
    assert!(!peer.live(&trusted));
    tx.send_replace(Some(Access {
        lease: trusted.clone(),
        until: Instant::now(),
    }));
    assert!(!peer.live(&trusted));
    drop(tx);
    assert!(peer.lease().is_none());
}

async fn simulate(listener: TcpListener, tls: tokio_rustls::TlsAcceptor) {
    let mut control = tls
        .accept(listener.accept().await.unwrap().0)
        .await
        .unwrap();
    negotiate(&mut control).await;
    signal_pressure(&mut control).await;
    let mut rpc = tls
        .accept(listener.accept().await.unwrap().0)
        .await
        .unwrap();
    echo_rpc(&mut rpc).await;
    assert!(control.read_u8().await.is_err());
    assert!(rpc.read_u8().await.is_err());
}

#[tokio::test]
async fn mutual_tls_cap_pressure_and_revocation_close_every_stream() {
    let (peer, tx, listener, server) = fixture().await;
    let tls = server.server(&lease(&peer.id)).unwrap();
    let worker = tokio::spawn(simulate(listener, tls));
    let test = async {
        let probe = client::Probe::connect(peer).await.unwrap();
        assert_eq!(probe.capacity, 5 * GIB);
        let session = probe.reserve(4 * GIB).await.unwrap();
        let mut rpc = TcpStream::connect(("127.0.0.1", session.port))
            .await
            .unwrap();
        rpc.write_u64(42).await.unwrap();
        assert_eq!(rpc.read_u64().await.unwrap(), 43);
        assert!(session.draining());
        tx.send_replace(None);
        worker.await.unwrap();
        assert!(rpc.read_u8().await.is_err());
        assert!(
            TcpStream::connect(("127.0.0.1", session.port))
                .await
                .is_err()
        );
    };
    timeout(Duration::from_secs(8), test).await.unwrap();
}

type Stream = tokio_rustls::server::TlsStream<TcpStream>;

async fn negotiate(control: &mut Stream) {
    assert_eq!(control.read_u8().await.unwrap(), b'C');
    for n in [16_384, PROBE] {
        let mut buf = vec![0; n];
        control.read_exact(&mut buf).await.unwrap();
        control.write_all(&buf).await.unwrap();
        control.flush().await.unwrap();
    }
}

async fn signal_pressure(control: &mut Stream) {
    control.write_u64(9 * GIB).await.unwrap();
    assert_eq!(control.read_u64().await.unwrap(), 4 * GIB);
    control.write_all(&[1, 2]).await.unwrap();
    assert_eq!(control.read_u8().await.unwrap(), 1);
}

async fn echo_rpc(rpc: &mut Stream) {
    assert_eq!(rpc.read_u8().await.unwrap(), b'R');
    let n = rpc.read_u64().await.unwrap();
    rpc.write_u64(n + 1).await.unwrap();
    rpc.flush().await.unwrap();
}
