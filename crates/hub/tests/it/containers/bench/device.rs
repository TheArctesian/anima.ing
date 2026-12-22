//! The SSH device of the benchmark. It has a thread of its own, so its work does not wait for the
//! thread of the hub, and no Nagle delay, as `sshd` has none.

use std::{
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

use super::listings;

pub const USER: &str = "operator";
pub const PASSWORD: &str = "a password of the bench device";

pub struct Device {
    pub port: u16,
    pub host_key: PublicKey,
    commands: Arc<AtomicUsize>,
}

impl Device {
    pub fn start() -> Self {
        let key = PrivateKey::from(Ed25519Keypair::from_seed(&[9; 32]));
        let host_key = key.public_key().clone();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let commands = Arc::new(AtomicUsize::new(0));
        let connection = Connection {
            listing: Arc::from(listings::containers().as_bytes()),
            storage: Arc::from(listings::storage().as_bytes()),
            commands: Arc::clone(&commands),
        };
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
            commands,
        }
    }

    pub fn commands(&self) -> usize {
        self.commands.load(Ordering::SeqCst)
    }

    /// What the device alone costs: a new connection, the sign-in and one command, by a bare client.
    pub async fn read_alone(&self, command: &str) -> usize {
        let stream = TcpStream::connect(("127.0.0.1", self.port)).await.unwrap();
        stream.set_nodelay(true).unwrap();
        let mut handle = client::connect_stream(Arc::default(), stream, Client)
            .await
            .unwrap();
        let signed_in = handle.authenticate_password(USER, PASSWORD).await.unwrap();
        assert!(signed_in.success());
        let mut channel = handle.channel_open_session().await.unwrap();
        channel.exec(true, command).await.unwrap();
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
    storage: Arc<[u8]>,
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
        let answer = if line.starts_with(b"docker ps") {
            &self.listing
        } else if line.starts_with(b"docker system df") {
            &self.storage
        } else {
            return session.channel_failure(channel);
        };
        self.commands.fetch_add(1, Ordering::SeqCst);
        session.channel_success(channel)?;
        session.data(channel, answer.to_vec())?;
        session.exit_status_request(channel, 0)?;
        session.eof(channel)?;
        session.close(channel)
    }
}
