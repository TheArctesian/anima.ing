//! A local HTTPS server for the tests of the zone and the authority: it keeps each request and
//! writes what the test gives for it. It listens on `127.0.0.1` with a certificate for
//! `localhost` that only the client of the test trusts.

use std::{
    fmt::Write as _,
    net::SocketAddr,
    sync::{Arc, Mutex, PoisonError},
};

use reqwest::Url;
use rustls::{
    ServerConfig,
    crypto::ring,
    pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
};
use tokio_rustls::TlsAcceptor;

use crate::{fleet::targets::AddressPolicy, work::routes::certificates::egress::Egress};

/// The largest request body the server reads.
const BODY_MAX: usize = 1024 * 1024;

/// One request as the server read it.
#[derive(Clone, Debug)]
pub(super) struct Seen {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Seen {
    pub(super) fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

type Answer = Arc<dyn Fn(&Seen, u16) -> Vec<u8> + Send + Sync>;

pub(super) struct Server {
    pub port: u16,
    root: Vec<u8>,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Server {
    pub(super) fn seen(&self) -> Vec<Seen> {
        self.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(super) fn url(&self, path: &str) -> Url {
        Url::parse(&format!("https://localhost:{}{path}", self.port)).unwrap()
    }

    /// The outbound path of the hub, permitted to reach this computer and trusting this server.
    pub(super) fn egress(&self) -> Egress {
        Egress::new(AddressPolicy::new(Vec::new()).allowing_loopback()).trusting(self.root.clone())
    }
}

/// An answer with `status`, the `headers` and `body`.
pub(super) fn reply(status: &str, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
    let mut head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (name, value) in headers {
        let _ = write!(head, "{name}: {value}\r\n");
    }
    head.push_str("\r\n");
    [head.as_bytes(), body].concat()
}

pub(super) async fn serve(
    answer: impl Fn(&Seen, u16) -> Vec<u8> + Send + Sync + 'static,
) -> Server {
    let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
        .await
        .unwrap();
    let port = listener.local_addr().unwrap().port();
    let (root, acceptor) = acceptor();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (keeper, answer): (_, Answer) = (Arc::clone(&seen), Arc::new(answer));
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (acceptor, answer, keeper) =
                (acceptor.clone(), Arc::clone(&answer), Arc::clone(&keeper));
            tokio::spawn(async move {
                let Ok(tls) = acceptor.accept(stream).await else {
                    return;
                };
                let mut reader = BufReader::new(tls);
                let Some(request) = read(&mut reader).await else {
                    return;
                };
                let written = answer(&request, port);
                keeper
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(request);
                let _ = reader.get_mut().write_all(&written).await;
                let _ = reader.get_mut().shutdown().await;
            });
        }
    });
    Server { port, root, seen }
}

async fn read<R: tokio::io::AsyncBufRead + Unpin>(reader: &mut R) -> Option<Seen> {
    let mut line = String::new();
    reader.read_line(&mut line).await.ok()?;
    let mut parts = line.split(' ');
    let (method, path) = (parts.next()?.to_owned(), parts.next()?.to_owned());
    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).await.ok()? == 0 || header == "\r\n" {
            break;
        }
        let (name, value) = header.trim_end().split_once(':')?;
        headers.push((name.to_owned(), value.trim().to_owned()));
    }
    let mut seen = Seen {
        method,
        path,
        headers,
        body: Vec::new(),
    };
    let length: usize = seen
        .header("content-length")
        .map_or(Some(0), |text| text.parse().ok())?;
    seen.body = vec![0; length.min(BODY_MAX)];
    reader.read_exact(&mut seen.body).await.ok()?;
    Some(seen)
}

fn acceptor() -> (Vec<u8>, TlsAcceptor) {
    let key = rcgen::KeyPair::generate().unwrap();
    let params = rcgen::CertificateParams::new(vec!["localhost".to_owned()]).unwrap();
    let der = params.self_signed(&key).unwrap().der().to_vec();
    let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(key.serialize_der()));
    let config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![der.clone().into()], key)
        .unwrap();
    (der, TlsAcceptor::from(Arc::new(config)))
}
