//! H183: what the proxy does with a live connection when the hub replaces the target of a route
//! and its table entry stays the same (docs/research/hosting/h183-route-transitions.md, finding
//! F2). The hub is a double whose table and machine the test sets; the proxy code is production
//! code. A replacement that keeps the name, the application and the reach (a move to a different
//! machine or port) keeps each open connection on the earlier machine, because the entry holds no
//! binding of the route. A change of the entry (here, the reach) or its absence ends the
//! connection at the next read of the table. These tests record today's behaviour for the
//! review: change them when the table carries a binding revision (T2 of the record).

use std::{
    collections::BTreeMap,
    io,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::{
    io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _, DuplexStream, duplex},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
    time::timeout,
};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{
    hub::Hub,
    serve::{Proxy, https::answer},
    settings,
    wire::{Counts, Dial, Named, Reach, StreamRoute, Table, Transport, WireError},
};

const NAME: &str = "photos.example.com";
const APPLICATION: Uuid = Uuid::from_u128(0x0190_a000_0000_7000_8009_0000_0000_0183);
const SWITCHING: &[u8] = b"HTTP/1.1 101 Switching Protocols\r\n\r\n";
const WAIT: Duration = Duration::from_secs(2);

/// What the table of the hub shows for the route.
#[derive(Clone, Copy)]
enum Shown {
    Name(Reach),
    Stream(u16),
    Nothing,
}

/// A hub whose table and whose machine for a new connection the test sets.
struct SwapHub {
    certificate: (String, String),
    shown: Mutex<Shown>,
    machine: Mutex<[u8; 3]>,
}

impl SwapHub {
    fn new(shown: Shown) -> Self {
        let key = rcgen::KeyPair::generate().unwrap();
        let params = rcgen::CertificateParams::new(vec![NAME.to_owned()]).unwrap();
        Self {
            certificate: (params.self_signed(&key).unwrap().pem(), key.serialize_pem()),
            shown: Mutex::new(shown),
            machine: Mutex::new(*b"old"),
        }
    }

    /// The hub replaces the target: a new connection reaches `machine`, and the table shows
    /// `shown`.
    fn replace(&self, shown: Shown, machine: [u8; 3]) {
        *self.shown.lock().unwrap() = shown;
        *self.machine.lock().unwrap() = machine;
    }
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "the trait gives each answer as a future; the double answers at once"
)]
impl Hub for SwapHub {
    type Stream = DuplexStream;

    async fn table(&self) -> Result<Table, WireError> {
        let mut table = Table::default();
        match *self.shown.lock().unwrap() {
            Shown::Name(reach) => table.names.push(Named {
                name: NAME.to_owned(),
                application: APPLICATION,
                chain_pem: self.certificate.0.clone(),
                key_pem: Zeroizing::new(self.certificate.1.clone()),
                reach,
                redirect_to: None,
            }),
            Shown::Stream(listen_port) => table.streams.push(StreamRoute {
                name: NAME.to_owned(),
                application: APPLICATION,
                transport: Transport::Tcp,
                listen_port,
                reach: Reach::Public,
            }),
            Shown::Nothing => {}
        }
        Ok(table)
    }

    async fn connect(&self, _dial: Dial) -> io::Result<DuplexStream> {
        let machine = *self.machine.lock().unwrap();
        let web = matches!(*self.shown.lock().unwrap(), Shown::Name(_));
        let (hub, end) = duplex(1024);
        tokio::spawn(machine_of(end, machine, web));
        Ok(hub)
    }

    async fn count(&self, _name: &str, _counts: Counts) -> Result<(), WireError> {
        Ok(())
    }
}

/// A machine that answers a WebSocket upgrade with `101` when `web`, and each later read with
/// its name.
async fn machine_of(mut end: DuplexStream, name: [u8; 3], web: bool) {
    let mut buffer = [0_u8; 1024];
    if web {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            let Ok(read @ 1..) = end.read(&mut buffer).await else {
                return;
            };
            head.extend_from_slice(&buffer[..read]);
        }
        if end.write_all(SWITCHING).await.is_err() {
            return;
        }
    }
    while let Ok(1..) = end.read(&mut buffer).await {
        if end.write_all(&name).await.is_err() {
            break;
        }
    }
}

fn proxy(hub: SwapHub) -> Arc<Proxy<SwapHub>> {
    let env: BTreeMap<String, String> = [
        ("ANIMA_ROUTE_PROXY_LISTEN", "127.0.0.1:443"),
        ("ANIMA_ROUTE_PROXY_HUB_SOCKET", "/run/anima/routes.sock"),
        ("ANIMA_ROUTE_PROXY_PRIVATE_ADDRESS", "100.64.0.1"),
        ("ANIMA_ROUTE_PROXY_PRIVATE_NETWORKS", "100.64.0.0/10"),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect();
    let settings = settings::from_env(&env).unwrap().unwrap();
    Arc::new(Proxy::new(hub, &settings).unwrap())
}

/// The name of the machine that answers one ping, or `None` when the connection ended.
async fn machine<S: AsyncRead + AsyncWrite + Unpin>(client: &mut S) -> Option<[u8; 3]> {
    client.write_all(b"ping").await.ok()?;
    let mut name = [0_u8; 3];
    match timeout(WAIT, client.read_exact(&mut name)).await {
        Ok(Ok(_)) => Some(name),
        _ => None,
    }
}

/// A WebSocket to the route through the public listener, after its `101`.
async fn websocket(proxy: &Arc<Proxy<SwapHub>>) -> (DuplexStream, JoinHandle<()>) {
    let (mut client, side) = duplex(4096);
    let held = Arc::clone(proxy);
    let visitor = "203.0.113.7".parse().unwrap();
    let serving =
        tokio::spawn(async move { answer(&held, side, (NAME, visitor), Reach::Public).await });
    client
        .write_all(b"GET /live HTTP/1.1\r\nhost: photos.example.com\r\nconnection: upgrade\r\nupgrade: websocket\r\nsec-websocket-key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n")
        .await
        .unwrap();
    let mut switching = vec![0_u8; SWITCHING.len()];
    client.read_exact(&mut switching).await.unwrap();
    assert_eq!(switching, SWITCHING);
    (client, serving)
}

#[tokio::test]
async fn h183_a_websocket_stays_on_the_replaced_machine_while_the_entry_is_unchanged() {
    let proxy = proxy(SwapHub::new(Shown::Name(Reach::Public)));
    assert_eq!(proxy.refresh().await.unwrap().serving, 1);
    let (mut open, serving) = websocket(&proxy).await;
    assert_eq!(machine(&mut open).await, Some(*b"old"));

    proxy.hub().replace(Shown::Name(Reach::Public), *b"new");
    assert_eq!(proxy.refresh().await.unwrap().serving, 1);
    let (mut fresh, _) = websocket(&proxy).await;
    assert_eq!(machine(&mut fresh).await, Some(*b"new"));
    assert_eq!(
        machine(&mut open).await,
        Some(*b"old"),
        "the open WebSocket still reaches the earlier machine after the replacement"
    );
    assert!(!serving.is_finished());

    proxy.hub().replace(Shown::Name(Reach::Private), *b"new");
    proxy.refresh().await.unwrap();
    timeout(WAIT, serving)
        .await
        .expect("a changed entry ends the open WebSocket at the read")
        .unwrap();
}

#[tokio::test]
async fn h183_a_tcp_stream_stays_on_the_replaced_machine_while_its_stream_route_is_unchanged() {
    let port = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let proxy = proxy(SwapHub::new(Shown::Stream(port)));
    proxy.refresh().await.unwrap();
    proxy.keep_streams().await;
    let mut open = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    assert_eq!(machine(&mut open).await, Some(*b"old"));

    proxy.hub().replace(Shown::Stream(port), *b"new");
    proxy.refresh().await.unwrap();
    proxy.keep_streams().await;
    let mut fresh = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    assert_eq!(machine(&mut fresh).await, Some(*b"new"));
    assert_eq!(
        machine(&mut open).await,
        Some(*b"old"),
        "the open stream still reaches the earlier machine after the replacement"
    );

    proxy.hub().replace(Shown::Nothing, *b"new");
    proxy.refresh().await.unwrap();
    proxy.keep_streams().await;
    let mut rest = Vec::new();
    let ended = timeout(WAIT, open.read_to_end(&mut rest)).await;
    assert!(
        matches!(ended, Ok(Ok(0))),
        "a stream that leaves the table ends at the read"
    );
}
