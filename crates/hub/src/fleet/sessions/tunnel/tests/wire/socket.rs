use std::time::Duration;

use axum::{Extension, extract::ConnectInfo};
use futures_util::{SinkExt as _, StreamExt as _};
use guac_protocol::Instruction;
use hyper::{body::Incoming, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use tokio::{
    io::{AsyncRead, AsyncWrite, DuplexStream, duplex},
    net::TcpStream,
    time::timeout,
};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, client_async, connect_async,
    tungstenite::{
        Error, Message,
        client::IntoClientRequest as _,
        handshake::client::{Request, Response},
        http::StatusCode,
        protocol::{
            CloseFrame,
            frame::{
                Frame,
                coding::{CloseCode, Data, OpCode},
            },
        },
    },
};
use tower::ServiceExt as _;

use super::{super::super::route::router, bench::Bench};

const WAIT: Duration = Duration::from_secs(5);

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Received {
    Text(String),
    Binary(Vec<u8>),
    Closed(Option<u16>),
}

/// `seen` keeps every text message, so a test can check what never reached the client.
pub(super) struct Socket<S = MaybeTlsStream<TcpStream>> {
    stream: WebSocketStream<S>,
    pub(super) seen: Vec<String>,
}

const GUACAMOLE: &str = "guacamole";
/// The app that decodes the picture itself (RA-084).
const PASSED: &str = "anima-vnc";

fn tunnel_request(url: &str, subprotocol: Option<&str>) -> Request {
    let mut request = url.into_client_request().unwrap();
    if let Some(name) = subprotocol {
        request
            .headers_mut()
            .insert("Sec-WebSocket-Protocol", name.parse().unwrap());
    }
    request
}

pub(super) async fn open_with(url: &str, subprotocol: bool) -> Result<Socket, StatusCode> {
    opened_as(url, subprotocol.then_some(GUACAMOLE)).await
}

/// The device's own VNC stream, in binary messages.
pub(super) async fn open_passed(url: &str) -> Result<Socket, StatusCode> {
    opened_as(url, Some(PASSED)).await
}

async fn opened_as(url: &str, subprotocol: Option<&str>) -> Result<Socket, StatusCode> {
    let request = tunnel_request(url, subprotocol);
    match timeout(WAIT, connect_async(request)).await.unwrap() {
        Ok((stream, response)) => Ok(Socket::accepted(stream, &response, subprotocol)),
        Err(Error::Http(response)) => {
            assert!(
                response.body().as_ref().is_none_or(Vec::is_empty),
                "a refusal has no body detail"
            );
            Err(response.status())
        }
        Err(other) => panic!("the tunnel request failed: {other}"),
    }
}

/// The real HTTP upgrade on a fixed-size pipe, independent of kernel socket buffering.
pub(super) async fn open_bounded(bench: &Bench) -> Socket<DuplexStream> {
    let (client, server) = duplex(2_048);
    let app = router(bench.route.clone()).layer(Extension(ConnectInfo(bench.served)));
    let service = service_fn(move |request: hyper::Request<Incoming>| app.clone().oneshot(request));
    tokio::spawn(async move {
        http1::Builder::new()
            .serve_connection(TokioIo::new(server), service)
            .with_upgrades()
            .await
            .unwrap();
    });
    let request = tunnel_request(&bench.url, Some(GUACAMOLE));
    let (stream, response) = timeout(WAIT, client_async(request, client))
        .await
        .expect("the bounded client receives its handshake")
        .expect("the bounded tunnel opens");
    Socket::accepted(stream, &response, Some(GUACAMOLE))
}

pub(super) async fn open(url: &str) -> Socket {
    open_with(url, true).await.expect("the tunnel opens")
}

impl<S: AsyncRead + AsyncWrite + Unpin> Socket<S> {
    fn accepted(
        stream: WebSocketStream<S>,
        response: &Response,
        subprotocol: Option<&str>,
    ) -> Self {
        assert_eq!(
            response.headers()["Sec-WebSocket-Protocol"],
            subprotocol.expect("the hub refuses a request without one"),
            "the hub echoes the subprotocol"
        );
        Self {
            stream,
            seen: Vec::new(),
        }
    }

    pub(super) async fn next(&mut self) -> Received {
        loop {
            let message = timeout(WAIT, self.stream.next()).await.expect("a message");
            match message {
                Some(Ok(Message::Text(text))) => {
                    self.seen.push(text.to_string());
                    return Received::Text(text.to_string());
                }
                Some(Ok(Message::Close(frame))) => {
                    // A browser sends the queued close echo before reporting the close.
                    let _ = timeout(WAIT, self.stream.flush()).await;
                    return Received::Closed(frame.map(|frame| u16::from(frame.code)));
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_))) => {}
                Some(Ok(Message::Binary(bytes))) => return Received::Binary(bytes.to_vec()),
                Some(Err(_)) | None => return Received::Closed(None),
            }
        }
    }

    pub(super) async fn text(&mut self) -> String {
        match self.next().await {
            Received::Text(text) => text,
            other => panic!("{other:?} while a text was due"),
        }
    }

    /// The next `count` bytes of the device's stream.
    pub(super) async fn picture(&mut self, count: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        while bytes.len() < count {
            match self.next().await {
                Received::Binary(more) => bytes.extend(more),
                other => panic!("{other:?} while a picture was due"),
            }
        }
        bytes
    }

    pub(super) async fn close_code(&mut self) -> Option<u16> {
        loop {
            if let Received::Closed(code) = self.next().await {
                return code;
            }
        }
    }

    pub(super) async fn send(&mut self, text: &str) {
        self.stream.send(Message::text(text)).await.unwrap();
    }

    pub(super) async fn send_unchecked_text(&mut self, bytes: &[u8]) {
        let frame = Frame::message(bytes.to_vec(), OpCode::Data(Data::Text), true);
        self.stream.send(Message::Frame(frame)).await.unwrap();
    }

    pub(super) async fn flood(&mut self, text: &str, count: usize) {
        for _ in 0..count {
            let sent = timeout(WAIT / 5, self.stream.send(Message::text(text))).await;
            if !matches!(sent, Ok(Ok(()))) {
                return;
            }
        }
    }

    pub(super) async fn send_binary(&mut self, bytes: &[u8]) {
        self.stream
            .send(Message::binary(bytes.to_vec()))
            .await
            .unwrap();
    }

    /// Closes with 1000, as a closing browser tab does; the hub's close echoes the code (RFC 6455 Section 5.5.1).
    pub(super) async fn close(&mut self) -> Option<u16> {
        let normal = CloseFrame {
            code: CloseCode::Normal,
            reason: "".into(),
        };
        self.stream.close(Some(normal)).await.unwrap();
        self.close_code().await
    }

    pub(super) fn drop_connection(self) {
        drop(self.stream);
    }
}

/// Decodes as guacamole-common-js 1.5.0 `WebSocketTunnel.onmessage` does: lengths count UTF-16
/// units, and only `;` ends an instruction.
pub(super) fn decoded_as_utf16(message: &str) -> Vec<Instruction> {
    let units: Vec<u16> = message.encode_utf16().collect();
    let mut instructions = Vec::new();
    let mut elements: Vec<String> = Vec::new();
    let mut start = 0;
    while start < units.len() {
        let dot = start
            + units[start..]
                .iter()
                .position(|&u| u == u16::from(b'.'))
                .unwrap();
        let length: usize = String::from_utf16(&units[start..dot])
            .unwrap()
            .parse()
            .expect("a decimal length");
        let end = (dot + 1 + length).min(units.len());
        elements.push(String::from_utf16_lossy(&units[dot + 1..end]));
        if units.get(end) == Some(&u16::from(b';')) {
            let opcode = elements.remove(0);
            instructions.push(Instruction::new(opcode, elements.drain(..)));
        }
        start = end + 1;
    }
    instructions
}
