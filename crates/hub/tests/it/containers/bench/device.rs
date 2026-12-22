//! The SSH device of the benchmark. It has a thread of its own, so its work does not wait for the
//! thread of the hub, and no Nagle delay, as `sshd` has none.

use std::{
    fmt::Write as _,
    future::ready,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use russh::{
    Channel, ChannelId, ChannelMsg, client,
    keys::{PrivateKey, PublicKey, PublicKeyOrCertificate, ssh_key::private::Ed25519Keypair},
    server::{self, Auth, Msg, Session},
};
use tokio::net::{TcpListener, TcpStream};

pub const USER: &str = "operator";
pub const PASSWORD: &str = "a password of the bench device";
pub const CONTAINERS: usize = 60;

pub struct Device {
    pub port: u16,
    pub host_key: PublicKey,
    pub listing_bytes: usize,
    commands: Arc<AtomicUsize>,
}

/// 60 containers in 12 Compose projects, one line each, in the form of the hub's `--format`.
fn listing() -> String {
    let mut lines = String::new();
    for i in 0..CONTAINERS {
        let project = i / 5;
        let line = serde_json::json!({
            "id": format!("{i:064x}"), "names": format!("project-{project}-service-{}-1", i % 5),
            "image": format!("registry.example.test/project-{project}/service-{}:1.{i}.0", i % 5),
            "state": if i % 9 == 0 { "exited" } else { "running" },
            "status": if i % 9 == 0 { "Exited (0) 3 days ago" } else { "Up 3 weeks (healthy)" },
            "ports": format!("0.0.0.0:{0}->8080/tcp, [::]:{0}->8080/tcp", 20_000 + i),
            "created": "2026-11-18 10:00:00 +0000 UTC", "project": format!("project-{project}"),
            "service": format!("service-{}", i % 5), "dir": format!("/srv/project-{project}"),
            "files": format!("/srv/project-{project}/compose.yaml"),
        });
        writeln!(lines, "{line}").unwrap();
    }
    lines
}

impl Device {
    pub fn start() -> Self {
        let key = PrivateKey::from(Ed25519Keypair::from_seed(&[9; 32]));
        let host_key = key.public_key().clone();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let commands = Arc::new(AtomicUsize::new(0));
        let listing = listing();
        let connection = Connection {
            listing: Arc::from(listing.as_bytes()),
            commands: Arc::clone(&commands),
        };
        let listing_bytes = listing.len();
        std::thread::spawn(move || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(accept(listener, key, connection));
        });
        Self {
            port,
            host_key,
            listing_bytes,
            commands,
        }
    }

    pub fn commands(&self) -> usize {
        self.commands.load(Ordering::SeqCst)
    }

    /// What the device alone costs: a new connection, the sign-in and one command, by a bare client.
    pub async fn read_alone(&self) -> usize {
        let stream = TcpStream::connect(("127.0.0.1", self.port)).await.unwrap();
        stream.set_nodelay(true).unwrap();
        let mut handle = client::connect_stream(Arc::default(), stream, Client)
            .await
            .unwrap();
        let signed_in = handle.authenticate_password(USER, PASSWORD).await.unwrap();
        assert!(signed_in.success());
        let mut channel = handle.channel_open_session().await.unwrap();
        channel.exec(true, "docker ps").await.unwrap();
        let mut bytes = 0;
        while let Some(message) = channel.wait().await {
            match message {
                ChannelMsg::Data { data } => bytes += data.len(),
                ChannelMsg::Close => break,
                _ => {}
            }
        }
        bytes
    }
}

async fn accept(listener: std::net::TcpListener, key: PrivateKey, connection: Connection) {
    let config = Arc::new(server::Config {
        keys: vec![key],
        auth_rejection_time: Duration::ZERO,
        ..server::Config::default()
    });
    let listener = TcpListener::from_std(listener).unwrap();
    while let Ok((stream, _)) = listener.accept().await {
        stream.set_nodelay(true).unwrap();
        let (config, connection) = (Arc::clone(&config), connection.clone());
        tokio::spawn(async move {
            if let Ok(session) = server::run_stream(config, stream, connection).await {
                let _ended = session.await;
            }
        });
    }
}

struct Client;

impl client::Handler for Client {
    type Error = russh::Error;

    fn check_server_key(
        &mut self,
        _key: &PublicKeyOrCertificate,
    ) -> impl Future<Output = Result<bool, Self::Error>> + Send {
        ready(Ok(true))
    }
}

#[derive(Clone)]
struct Connection {
    listing: Arc<[u8]>,
    commands: Arc<AtomicUsize>,
}

impl server::Handler for Connection {
    type Error = russh::Error;

    fn auth_password(
        &mut self,
        user: &str,
        password: &str,
    ) -> impl Future<Output = Result<Auth, Self::Error>> + Send {
        let right = user == USER && password == PASSWORD;
        ready(Ok(if right { Auth::Accept } else { Auth::reject() }))
    }

    async fn channel_open_session(
        &mut self,
        _channel: Channel<Msg>,
        reply: server::ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        reply.accept().await;
        Ok(())
    }

    fn exec_request(
        &mut self,
        channel: ChannelId,
        line: &[u8],
        session: &mut Session,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send {
        ready(self.answer(channel, line, session))
    }
}

impl Connection {
    fn answer(
        &self,
        channel: ChannelId,
        line: &[u8],
        session: &mut Session,
    ) -> Result<(), russh::Error> {
        if !line.starts_with(b"docker ps") {
            return session.channel_failure(channel);
        }
        self.commands.fetch_add(1, Ordering::SeqCst);
        session.channel_success(channel)?;
        session.data(channel, self.listing.to_vec())?;
        session.exit_status_request(channel, 0)?;
        session.eof(channel)?;
        session.close(channel)
    }
}
