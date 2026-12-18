//! A route end to end (task H21, R-390): the round of the hub proves the name and orders its
//! certificate, the hub serves the socket of the interface, and the route proxy reads the table
//! through it and relays a TLS request to the application. The link and the machine are doubles;
//! the hub's record of the application (task H6) is set by hand.

use std::{collections::BTreeMap, io, net::SocketAddr, os::unix::fs::MetadataExt as _, sync::Arc};

use anima_route_proxy::{
    hub::HubSocket,
    serve::{Proxy, https},
    settings,
    wire::Reach,
};
use async_trait::async_trait;
use rustls::{ClientConfig, RootCertStore, pki_types::ServerName};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _, duplex},
    net::{TcpListener, TcpStream},
};
use tokio_rustls::TlsConnector;

use super::{
    door::door,
    support::{FakeDns, HUB, now, settings as route_settings, shaped, web},
};
use crate::{
    fleet::credentials::{Secret, test_vault},
    work::routes::{
        self, Ordering,
        certificates::{IssueError, Issued, Issuer},
        door::{Connector, Stream, bind, serve},
        kinds::Access,
        names::RouteName,
        proof::record_value,
    },
};

const ANSWER: &[u8] = b"HTTP/1.1 200 OK\r\ncontent-length: 5\r\nconnection: close\r\n\r\nhello";

/// An issuer that signs each name itself, so a real TLS client can trust it.
#[derive(Default)]
struct SelfSigned {
    chains: std::sync::Mutex<Vec<String>>,
}

#[async_trait]
impl Issuer for SelfSigned {
    async fn issue(&self, name: &RouteName) -> Result<Issued, IssueError> {
        let key = rcgen::KeyPair::generate().map_err(|_| IssueError::Refused)?;
        let params = rcgen::CertificateParams::new(vec![name.to_string()])
            .map_err(|_| IssueError::Refused)?;
        let certificate = params.self_signed(&key).map_err(|_| IssueError::Refused)?;
        self.chains.lock().unwrap().push(certificate.pem());
        Ok(Issued {
            chain_pem: certificate.pem(),
            key_pem: Secret::new(key.serialize_pem().into_bytes()),
            not_after: now() + chrono::TimeDelta::days(90),
        })
    }
}

/// The machine behind the link: it reads the request and answers `hello`.
struct Machine;

#[async_trait]
impl Connector for Machine {
    async fn connect(&self, _address: SocketAddr) -> io::Result<Box<dyn Stream>> {
        let (mut machine, hub) = duplex(1 << 16);
        tokio::spawn(async move {
            let mut head = Vec::new();
            let mut byte = [0_u8; 1];
            while !head.ends_with(b"\r\n\r\n") && machine.read_exact(&mut byte).await.is_ok() {
                head.push(byte[0]);
            }
            machine.write_all(ANSWER).await.ok();
        });
        Ok(Box::new(hub))
    }
}

/// Adds `name` with `access`, publishes its proof token and gives the route.
async fn added(pool: &sqlx::PgPool, dns: &FakeDns, name: &str, access: Access) {
    let mut conn = pool.acquire().await.unwrap();
    let mut shape = web(3000);
    shape.access = access;
    let route = routes::add(
        (pool, &route_settings()),
        &mut conn,
        &shaped(name, shape),
        now(),
    )
    .await
    .unwrap()
    .route;
    dns.set_txt(
        &format!("_anima.{name}"),
        &[record_value(HUB, &route.token)],
    );
}

/// A TLS GET of `name` on `address`, trusting `chain`; the answer, empty when the proxy closes.
async fn get(address: SocketAddr, name: &str, chains: &[String]) -> Vec<u8> {
    let mut roots = RootCertStore::empty();
    for chain in chains {
        let der = rustls_pemfile_der(chain);
        roots.add(der.into()).unwrap();
    }
    // Workspace builds on macOS can link both Rustls providers. Select the
    // hub's provider locally, without changing the process-wide default.
    let config =
        ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
    let tcp = TcpStream::connect(address).await.unwrap();
    let server = ServerName::try_from(name.to_owned()).unwrap();
    let Ok(mut tls) = TlsConnector::from(Arc::new(config))
        .connect(server, tcp)
        .await
    else {
        return Vec::new();
    };
    let request = format!("GET / HTTP/1.1\r\nhost: {name}\r\n\r\n");
    tls.write_all(request.as_bytes()).await.unwrap();
    let mut answer = Vec::new();
    tls.read_to_end(&mut answer).await.ok();
    answer
}

/// The DER of the one certificate in `pem`.
fn rustls_pemfile_der(pem: &str) -> Vec<u8> {
    use base64::Engine as _;
    let body: String = pem
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect();
    base64::engine::general_purpose::STANDARD
        .decode(body)
        .unwrap()
}

db_test! {
    async fn a_private_route_serves_end_to_end_and_a_public_one_waits(pool: PgPool) {
        let dns = FakeDns::default();
        added(&pool, &dns, "photos.example.com", Access::Private).await;
        added(&pool, &dns, "blog.example.com", Access::Public).await;
        // The hub's record of the application (task H6) is not built: set it as a double.
        sqlx::query("UPDATE routes.route SET application_recorded = true")
            .execute(&pool)
            .await
            .unwrap();

        let (vault, issuer) = (test_vault(), SelfSigned::default());
        let ordering = Ordering { db: &pool, vault: &vault, resolver: &dns, issuer: &issuer };
        let done = routes::round(ordering, &route_settings(), now()).await.unwrap();
        assert_eq!((done.checked, done.proven, done.renewed.stored), (2, 2, 2));

        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("routes.sock");
        let listener = bind(&path).unwrap();
        let mut hub = door(&pool, Arc::new(Machine), 4);
        hub.proxy_uid = std::fs::metadata(&path).unwrap().uid();
        let serving = tokio::spawn(serve(listener, Arc::new(hub)));

        // Only the private listener binds. macOS does not configure the second loopback alias.
        let env: BTreeMap<String, String> = [
            ("ANIMA_ROUTE_PROXY_LISTEN", "127.0.0.2:8443"),
            ("ANIMA_ROUTE_PROXY_HUB_SOCKET", path.to_str().unwrap()),
            ("ANIMA_ROUTE_PROXY_PRIVATE_ADDRESS", "127.0.0.1"),
            ("ANIMA_ROUTE_PROXY_PRIVATE_NETWORKS", "127.0.0.0/8"),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
        let proxy_settings = settings::from_env(&env).unwrap().unwrap();
        let proxy = Arc::new(Proxy::new(HubSocket(path.clone()), &proxy_settings).unwrap());
        let (names, left_out) = proxy.refresh().await.unwrap();
        assert_eq!((names, left_out.len()), (1, 0), "only the private route serves");

        let private = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = private.local_addr().unwrap();
        let proxying = tokio::spawn(https::serve(Arc::clone(&proxy), private, Reach::Private));
        let chains = issuer.chains.lock().unwrap().clone();

        let answer = get(address, "photos.example.com", &chains).await;
        assert!(answer.starts_with(b"HTTP/1.1 200"), "{}", String::from_utf8_lossy(&answer));
        assert!(answer.ends_with(b"hello"));
        assert!(
            get(address, "blog.example.com", &chains).await.is_empty(),
            "a public route waits for the consent at the machine"
        );
        proxying.abort();
        serving.abort();
    }
}
