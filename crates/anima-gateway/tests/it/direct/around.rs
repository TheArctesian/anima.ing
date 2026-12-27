//! What is around the direct process: the link that starts it, the hub at the end of its control stream,
//! and the client.

use std::collections::VecDeque;
use std::time::Duration;

use anima_gateway::direct;
use futures_util::{SinkExt as _, StreamExt as _};
use guac_protocol::{ConnectParams, Decoder, Display, Instruction, encode};
use session_relay::control::{FromDevice, FromHub, Lines, Open, write_line};
use session_relay::{Desktop, Picture, Policy, Transfer};
use tokio::io::{
    AsyncBufReadExt as _, AsyncWriteExt as _, BufReader, DuplexStream, ReadHalf, WriteHalf,
    copy_bidirectional, duplex, split,
};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::client::IntoClientRequest as _;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::{Error, Message};
use tokio_tungstenite::{WebSocketStream, client_async};

const WAIT: Duration = Duration::from_secs(10);
const SECRET: &str = "the-secret-of-the-door";

/// The direct process with its link: `open_ports` is the link's own list.
pub(super) struct Shown {
    from_device: Lines<ReadHalf<DuplexStream>>,
    to_device: WriteHalf<DuplexStream>,
    client: Option<oneshot::Sender<DuplexStream>>,
    running: JoinHandle<Result<(), direct::Error>>,
}

impl Shown {
    pub(super) async fn start(open_ports: &[u16]) -> Self {
        let door = TcpListener::bind("127.0.0.1:0").await.expect("a door");
        let listen = door.local_addr().expect("its address");
        let (client, came) = oneshot::channel();
        tokio::spawn(link(door, open_ports.to_vec(), came));
        let (hub, device) = duplex(1 << 16);
        let (from_link, to_link) = split(device);
        let running = tokio::spawn(direct::run(from_link, to_link));
        let (from_device, mut to_device) = split(hub);
        let first = format!("{{\"listen\":\"{listen}\",\"secret\":\"{SECRET}\"}}\n");
        to_device
            .write_all(first.as_bytes())
            .await
            .expect("the door is told");
        Self {
            from_device: Lines::new(from_device),
            to_device,
            client: Some(client),
            running,
        }
    }

    /// The client's connection, with its request.
    pub(super) fn ask(&mut self, query: &str, subprotocol: Option<&'static str>) -> Asking {
        let (near, far) = duplex(1 << 16);
        let came = self.client.take().expect("one client");
        assert!(came.send(far).is_ok(), "the link waits for the client");
        let mut request = format!("ws://localhost/tunnel?{query}")
            .into_client_request()
            .expect("a request");
        if let Some(name) = subprotocol {
            request
                .headers_mut()
                .insert("Sec-WebSocket-Protocol", HeaderValue::from_static(name));
        }
        tokio::spawn(async move {
            let (socket, _) = timeout(WAIT, client_async(request, near))
                .await
                .expect("an answer in time")?;
            Ok(Client {
                socket,
                decoder: Decoder::new(),
                waiting: VecDeque::new(),
            })
        })
    }

    pub(super) async fn told(&mut self) -> Option<FromDevice> {
        timeout(WAIT, self.from_device.next())
            .await
            .expect("the device says it in time")
            .expect("a line that reads")
    }

    /// The next line that is no report.
    pub(super) async fn decided(&mut self) -> Option<FromDevice> {
        loop {
            let line = self.told().await;
            if !matches!(line, Some(FromDevice::Client(_) | FromDevice::Lag(_))) {
                return line;
            }
        }
    }

    pub(super) async fn say(&mut self, line: &FromHub) {
        write_line(&mut self.to_device, line)
            .await
            .expect("the device reads");
    }

    /// The control stream is gone, as when the hub stops.
    pub(super) async fn hang_up(&mut self) {
        self.to_device.shutdown().await.expect("closed");
    }

    pub(super) async fn over(self) {
        timeout(WAIT, self.running)
            .await
            .expect("the process ends")
            .expect("no panic")
            .expect("no fault");
    }
}

pub(super) type Asking = JoinHandle<Result<Client, Error>>;

async fn link(door: TcpListener, open_ports: Vec<u16>, client: oneshot::Receiver<DuplexStream>) {
    let mut client = Some(client);
    while let Ok((stream, _)) = door.accept().await {
        let mut stream = BufReader::with_capacity(1, stream);
        let mut line = String::new();
        let _ = stream.read_line(&mut line).await;
        let mut stream = stream.into_inner();
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[..] {
            ["viewer", SECRET] => {
                let came = client.take().expect("the process asks once");
                tokio::spawn(async move {
                    if let Ok(mut client) = came.await {
                        let _ = stream.write_all(b"ok\n").await;
                        let _ = copy_bidirectional(&mut stream, &mut client).await;
                    }
                });
            }
            ["display", SECRET, port] => {
                let port = port.parse().expect("a port");
                if open_ports.contains(&port) {
                    let mut display = TcpStream::connect(("127.0.0.1", port))
                        .await
                        .expect("the display server");
                    let _ = stream.write_all(b"ok\n").await;
                    tokio::spawn(async move {
                        let _ = copy_bidirectional(&mut stream, &mut display).await;
                    });
                }
            }
            _ => panic!("the link does not know this line"),
        }
    }
}

pub(super) struct Client {
    socket: WebSocketStream<DuplexStream>,
    decoder: Decoder,
    waiting: VecDeque<Instruction>,
}

impl Client {
    pub(super) async fn send(&mut self, instruction: &Instruction) {
        self.socket
            .send(Message::text(encode(instruction)))
            .await
            .expect("sent");
    }

    pub(super) async fn send_bytes(&mut self, bytes: &[u8]) {
        let message = Message::binary(bytes.to_vec());
        self.socket.send(message).await.expect("sent");
    }

    /// The next bytes of a picture that the client decodes itself.
    pub(super) async fn next_bytes(&mut self) -> Vec<u8> {
        loop {
            let message = timeout(WAIT, self.socket.next())
                .await
                .expect("the device sends in time");
            match message {
                Some(Ok(Message::Binary(bytes))) => return bytes.to_vec(),
                Some(Ok(Message::Text(_))) => {}
                other => panic!("no bytes of a picture: {other:?}"),
            }
        }
    }

    /// The next instruction, or the close code.
    pub(super) async fn next(&mut self) -> Result<Instruction, u16> {
        loop {
            if let Some(instruction) = self.waiting.pop_front() {
                return Ok(instruction);
            }
            let message = timeout(WAIT, self.socket.next())
                .await
                .expect("the device sends in time");
            match message {
                Some(Ok(Message::Text(text))) => self
                    .waiting
                    .extend(self.decoder.feed(text.as_bytes()).expect("it decodes")),
                Some(Ok(Message::Close(Some(frame)))) => {
                    // The answer to the close goes out with the next read.
                    let _ = timeout(WAIT, self.socket.next()).await;
                    return Err(frame.code.into());
                }
                Some(Ok(_)) => {}
                other => panic!("the device left with no close code: {other:?}"),
            }
        }
    }

    pub(super) async fn close_code(&mut self) -> u16 {
        loop {
            if let Err(code) = self.next().await {
                return code;
            }
        }
    }

    pub(super) async fn leave(mut self) {
        self.socket.close(None).await.expect("closed");
    }
}

/// Every switch of VNC is on.
pub(super) const POLICY: Policy = Policy {
    desktop: Desktop::Vnc,
    view_only: false,
    picture: Picture::Drawn,
    transfer: Transfer {
        upload: true,
        download: true,
        copy: true,
        paste: true,
    },
    microphone: false,
    shared_drive: false,
};

/// What the hub sends. Its `hostname` is of another computer: a direct session must not go there.
///
/// The hub also gives the gateway its own switches. They are here only for a passed picture, where the
/// gateway alone can read the messages: a drawn session shows that the relay of the device is a guard too.
pub(super) fn open(port: u16, policy: Policy) -> FromHub {
    let mut values = vec![
        ("hostname", "192.0.2.1"),
        ("port", "1"),
        ("password", "secret12"),
    ];
    if policy.picture == Picture::Passed {
        values.push(("pass-through", "true"));
        if !policy.transfer.paste {
            values.push(("disable-paste", "true"));
        }
    }
    let values = values
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    let params = ConnectParams {
        display: Display {
            width: 800,
            height: 600,
            dpi: 96,
        },
        timezone: "UTC".to_owned(),
        name: "operator".to_owned(),
        audio: &[],
        video: &[],
        values,
    };
    FromHub::Open(Box::new(Open::new(port, policy, params)))
}
