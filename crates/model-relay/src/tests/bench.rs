//! The time that the relay adds to a request of an agent program: to the first part of the
//! answer, and to each part after it. The provider is played on loopback, with TLS on both sides
//! as in use, and once more with a round trip of 20 ms before it:
//! `cargo test --release -p model-relay --lib bench -- --ignored --nocapture`

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use bytes::Bytes;
use http_body_util::{BodyExt as _, Full};
use hyper::client::conn::http1::SendRequest;
use hyper::{Request, StatusCode};
use hyper_util::rt::TokioIo;
use rustls::pki_types::pem::PemObject as _;
use rustls::pki_types::{CertificateDer, ServerName};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::time::sleep_until;

use super::streams::tls_listener;
use crate::Relay;
use crate::tls::Identity;
use crate::upstream::{Program, Trust, Upstream, Upstreams};

/// A request of a long conversation.
const REQUEST_BYTES: usize = 200_000;
const PARTS: usize = 40;
/// A part of a streamed answer, which starts with the time when the provider wrote it.
const PART_BYTES: usize = 160;
const STAMP_DIGITS: usize = 20;
const BETWEEN_PARTS: Duration = Duration::from_millis(2);
const ROUND_TRIP: Duration = Duration::from_millis(20);
const WARM_UPS: usize = 5;
const REQUESTS: usize = 60;

/// The played provider: its port, its certificate and the connections that it took.
struct Provider {
    port: u16,
    certificate: Vec<u8>,
    connections: Arc<AtomicUsize>,
}

/// Starts a provider that answers each request in [`PARTS`] parts, and keeps its connections.
async fn provider(epoch: Instant) -> Provider {
    let (listener, acceptor, certificate) = tls_listener().await;
    let port = listener.local_addr().expect("an address").port();
    let connections = Arc::new(AtomicUsize::new(0));
    let taken = connections.clone();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            taken.fetch_add(1, Ordering::Relaxed);
            stream.set_nodelay(true).expect("no delay");
            let acceptor = acceptor.clone();
            tokio::spawn(async move {
                let mut stream = BufReader::new(acceptor.accept(stream).await.expect("TLS"));
                while request_read(&mut stream).await {
                    answer(&mut stream, epoch).await;
                }
            });
        }
    });
    Provider {
        port,
        certificate,
        connections,
    }
}

/// One streamed answer: each part says when it was written.
async fn answer(stream: &mut (impl tokio::io::AsyncWrite + Unpin), epoch: Instant) {
    let head = b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n";
    stream.write_all(head).await.expect("written");
    for part in 0..PARTS {
        if part > 0 {
            tokio::time::sleep(BETWEEN_PARTS).await;
        }
        let stamp = epoch.elapsed().as_nanos();
        let chunk = format!("{PART_BYTES:x}\r\n{stamp:0STAMP_DIGITS$}{:.<140}\r\n", "");
        stream.write_all(chunk.as_bytes()).await.expect("written");
        stream.flush().await.expect("sent");
    }
    stream.write_all(b"0\r\n\r\n").await.expect("written");
    stream.flush().await.expect("sent");
}

/// Reads one whole request; `false` when the connection ended.
async fn request_read(stream: &mut (impl tokio::io::AsyncBufRead + Unpin)) -> bool {
    let mut length = 0;
    loop {
        let mut line = String::new();
        if stream.read_line(&mut line).await.unwrap_or(0) == 0 {
            return false;
        }
        if line == "\r\n" {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().expect("a length");
        }
    }
    let mut body = vec![0; length];
    stream.read_exact(&mut body).await.expect("the body");
    assert_eq!(length, REQUEST_BYTES, "the whole request came");
    true
}

/// A port that leads to `port` over a line of [`ROUND_TRIP`], the handshake of TCP included.
async fn distant(port: u16) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let near = listener.local_addr().expect("an address").port();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                tokio::time::sleep(ROUND_TRIP).await;
                let far = TcpStream::connect(("127.0.0.1", port))
                    .await
                    .expect("a connection");
                stream.set_nodelay(true).expect("no delay");
                far.set_nodelay(true).expect("no delay");
                let (near_read, near_write) = stream.into_split();
                let (far_read, far_write) = far.into_split();
                delayed(near_read, far_write);
                delayed(far_read, near_write);
            });
        }
    });
    near
}

/// Passes the bytes on, each after half of [`ROUND_TRIP`].
fn delayed(mut from: OwnedReadHalf, mut to: OwnedWriteHalf) {
    let (sender, mut line) = mpsc::unbounded_channel::<(tokio::time::Instant, Bytes)>();
    tokio::spawn(async move {
        let mut buffer = vec![0; 65_536];
        while let Ok(count @ 1..) = from.read(&mut buffer).await {
            let due = tokio::time::Instant::now() + ROUND_TRIP / 2;
            if sender
                .send((due, Bytes::copy_from_slice(&buffer[..count])))
                .is_err()
            {
                return;
            }
        }
    });
    tokio::spawn(async move {
        while let Some((due, bytes)) = line.recv().await {
            sleep_until(due).await;
            if to.write_all(&bytes).await.is_err() {
                return;
            }
        }
    });
}

/// An agent program: one connection with TLS, which it keeps for all its requests.
struct Agent {
    sender: SendRequest<Full<Bytes>>,
    path: String,
    epoch: Instant,
}

/// The times of the requests of one agent program.
#[derive(Default)]
struct Times {
    first: Vec<Duration>,
    /// From the write at the provider to the read at the program, for the parts after the first.
    parts: Vec<Duration>,
}

impl Agent {
    async fn connect((host, port): (&'static str, u16), root: &[u8], path: String) -> Self {
        let mut roots = rustls::RootCertStore::empty();
        roots
            .add(CertificateDer::from(root.to_vec()))
            .expect("a root");
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("TLS")
            .with_root_certificates(roots)
            .with_no_client_auth();
        let stream = TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("a connection");
        stream.set_nodelay(true).expect("no delay");
        let name = ServerName::try_from(host).expect("a name");
        let secure = tokio_rustls::TlsConnector::from(Arc::new(config))
            .connect(name, stream)
            .await
            .expect("TLS");
        let (sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(secure))
            .await
            .expect("HTTP");
        tokio::spawn(connection);
        Self {
            sender,
            path,
            epoch: Instant::now(),
        }
    }

    async fn ask(&mut self, body: Bytes, times: &mut Times) {
        self.sender.ready().await.expect("a kept connection");
        let request = Request::post(&self.path)
            .header("host", "localhost")
            .header("authorization", "Bearer bench")
            .body(Full::new(body))
            .expect("a request");
        let started = Instant::now();
        let answer = self.sender.send_request(request).await.expect("an answer");
        assert_eq!(answer.status(), StatusCode::OK);
        let mut answer = answer.into_body();
        let mut bytes = 0;
        while let Some(frame) = answer.frame().await {
            let read = self.epoch.elapsed();
            let part = frame.expect("no fault").into_data().expect("bytes");
            if bytes == 0 {
                times.first.push(started.elapsed());
            } else {
                let stamp = std::str::from_utf8(&part[..STAMP_DIGITS]).expect("digits");
                let written = Duration::from_nanos(stamp.parse().expect("a time"));
                times.parts.push(read.saturating_sub(written));
            }
            bytes += part.len();
        }
        assert_eq!(bytes, PARTS * PART_BYTES, "the whole answer came");
    }
}

fn median(mut samples: Vec<Duration>) -> f64 {
    samples.sort_unstable();
    samples[samples.len() / 2].as_secs_f64() * 1000.0
}

/// Times requests straight to the provider at `port` and through a relay before it, in turn, and
/// prints both and what the relay adds.
async fn compare(name: &str, provider: &Provider, (port, epoch): (u16, Instant)) {
    let host = Upstream {
        host: "localhost".to_owned(),
        port,
        trust: Trust::Root(provider.certificate.clone()),
        prefix: "",
    };
    let upstreams = Upstreams {
        anthropic: host.clone(),
        openai: host.clone(),
        chatgpt: host,
    };
    let identity = Identity::generate().expect("an identity");
    let relay = Relay::listen(upstreams, Some(identity))
        .await
        .expect("a relay");
    let base = relay
        .open("thread-bench", Program::ClaudeCode)
        .expect("open");
    let secret = base.rsplit('/').next().expect("a secret");
    let root = CertificateDer::from_pem_slice(relay.certificate().as_bytes()).expect("a root");
    let path = format!("/{secret}/v1/messages");
    let mut relayed = Agent::connect(("127.0.0.1", relay.address.port()), &root, path).await;
    let messages = "/v1/messages".to_owned();
    let mut direct = Agent::connect(("localhost", port), &provider.certificate, messages).await;
    (relayed.epoch, direct.epoch) = (epoch, epoch);

    let body = Bytes::from(vec![b'x'; REQUEST_BYTES]);
    let (mut with, mut without) = (Times::default(), Times::default());
    for _ in 0..WARM_UPS {
        relayed.ask(body.clone(), &mut Times::default()).await;
        direct.ask(body.clone(), &mut Times::default()).await;
    }
    let before = provider.connections.load(Ordering::Relaxed);
    for _ in 0..REQUESTS {
        relayed.ask(body.clone(), &mut with).await;
        direct.ask(body.clone(), &mut without).await;
    }
    let made = provider.connections.load(Ordering::Relaxed) - before;
    let (first, plain) = (median(with.first), median(without.first));
    let (later, plain_later) = (median(with.parts), median(without.parts));
    println!("METRIC {name}.first.added {:.3} ms", first - plain);
    println!("METRIC {name}.first.relay {first:.3} ms");
    println!("METRIC {name}.first.direct {plain:.3} ms");
    println!("METRIC {name}.part.added {:.4} ms", later - plain_later);
    println!("METRIC {name}.part.relay {later:.4} ms");
    println!("METRIC {name}.part.direct {plain_later:.4} ms");
    println!("METRIC {name}.connections {made} count");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a benchmark; run it alone and in release form"]
async fn sa6_bench_what_the_relay_adds_to_a_request() {
    let epoch = Instant::now();
    let provider = provider(epoch).await;
    compare("Relay", &provider, (provider.port, epoch)).await;
    let distant = distant(provider.port).await;
    compare("Relay.20ms", &provider, (distant, epoch)).await;
}
