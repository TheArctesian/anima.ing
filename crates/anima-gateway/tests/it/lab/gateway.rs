//! The built gateway program, started for one test, and the end reason of each of its sessions.

use std::net::SocketAddr;
use std::process::Stdio;
use std::time::Duration;

use guac_protocol::{ArgValues, Instruction};
use tokio::io::{AsyncBufReadExt as _, BufReader};
use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use tokio::time::timeout;

use super::hub::{Hub, values};
use super::inside;
use super::servers::Server;

/// What a worker writes when its session ends, before the reason (`main.rs`).
const SESSION_ENDED: &str = "anima-gateway: session ended: ";

pub(crate) struct Gateway {
    _program: Child,
    port: u16,
    /// The end reason of each session, in the order the sessions ended.
    ends: mpsc::UnboundedReceiver<String>,
}

impl Gateway {
    /// The program chooses its port: a port chosen here and freed could be taken first.
    pub(crate) async fn start() -> Self {
        let mut program = Command::new(crate::program())
            .args(["listen", "127.0.0.1:0"])
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .expect("the program starts");
        let mut lines = BufReader::new(program.stderr.take().expect("its standard error")).lines();
        let first = timeout(Duration::from_secs(10), lines.next_line())
            .await
            .expect("the program listens in time")
            .expect("its standard error is read")
            .expect("the program says where it listens");
        let port = first
            .rsplit(':')
            .next()
            .and_then(|port| port.parse().ok())
            .unwrap_or_else(|| panic!("a port in {first:?}"));
        let (ended, ends) = mpsc::unbounded_channel();
        // The workers write to the same standard error; it is read to its end, so no one waits.
        tokio::spawn(async move {
            while let Ok(Some(line)) = lines.next_line().await {
                if let Some(reason) = line.strip_prefix(SESSION_ENDED) {
                    let _ = ended.send(reason.to_owned());
                }
            }
        });
        Self {
            _program: program,
            port,
            ends,
        }
    }

    pub(crate) async fn connect(&self) -> TcpStream {
        let stream = TcpStream::connect(("127.0.0.1", self.port))
            .await
            .expect("the program accepts");
        stream.set_nodelay(true).expect("no delay");
        stream
    }

    /// A session with `server` at `address`, its own or a slow link in front of it, with the
    /// client's view at the size `view`. `Err` holds the `error` that refused the handshake.
    pub(crate) async fn open(
        &self,
        server: &Server,
        address: SocketAddr,
        view: (u32, u32),
    ) -> Result<Hub, Instruction> {
        self.open_with(server, values_for(server, address).await, view)
            .await
    }

    /// A session with `server` with the values of `connect` that the test chose.
    pub(crate) async fn open_with(
        &self,
        server: &Server,
        values: ArgValues,
        view: (u32, u32),
    ) -> Result<Hub, Instruction> {
        let protocol = if server.rdp { "rdp" } else { "vnc" };
        Hub::open(self.connect().await, protocol, values, view).await
    }

    /// Why the next session ended, in the words of the worker (`Ended` of `session.rs`).
    pub(crate) async fn ended(&mut self) -> String {
        timeout(Duration::from_secs(30), self.ends.recv())
            .await
            .expect("a session ends in time")
            .expect("the program runs")
    }
}

/// What the hub sends in `connect` for `server` at `address`, with the pin read from its container.
pub(crate) async fn values_for(server: &Server, address: SocketAddr) -> ArgValues {
    let pin = match server.pin {
        Some(file) => inside::run(server, &format!("cat {file}")).await,
        None => String::new(),
    };
    values(server, address, &pin)
}
