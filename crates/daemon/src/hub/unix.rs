//! Nothing is written to the `anima-link` socket before its peer passes [`super::peer`]: on a
//! new connection, and again on a [`kept`] one before each request.
mod kept;

use super::{
    Call,
    answer::{Answer, Cause, answer},
    body::Body,
    peer::{Expected, Peer, PeerError},
};
use bytes::Bytes;
use daemon_core::device_key::HEADER;
use http_body_util::{BodyExt as _, Full};
use hyper::{
    Request,
    header::{AUTHORIZATION, CONTENT_TYPE, HOST},
};
use hyper_util::rt::TokioIo;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tokio::net::UnixStream;

#[derive(Clone)]
pub(super) struct Local {
    socket: PathBuf,
    limit: Duration,
    expected: Expected,
    #[cfg(target_os = "linux")]
    identity: Option<super::link_identity::LinkIdentity>,
}

impl Local {
    pub(super) const fn new(socket: PathBuf, limit: Duration, expected: Expected) -> Self {
        Self {
            socket,
            limit,
            expected,
            #[cfg(target_os = "linux")]
            identity: None,
        }
    }

    pub(super) async fn post<T>(
        &self,
        call: (Call<'_>, Option<String>),
        read_ok: impl FnOnce(u16, &[u8]) -> Option<T>,
    ) -> Answer<T> {
        match tokio::time::timeout(self.limit, self.exchange(call, read_ok)).await {
            Ok(answer) => answer,
            Err(_) => Answer::Failed(Cause::Timeout),
        }
    }

    pub(super) async fn connect(&self) -> Result<UnixStream, Cause> {
        let stream = checked(&self.socket, &self.expected).await?;
        #[cfg(target_os = "linux")]
        if let Some(identity) = &self.identity
            && !identity.admits(peer(&stream)?.process).await
        {
            return Err(Cause::NotTheLink);
        }
        Ok(stream)
    }

    /// Whether a request may go to `peer`, as [`Self::connect`] checks it.
    async fn admits(&self, peer: Peer) -> bool {
        let admitted = self.expected.admit(peer).await.is_ok();
        #[cfg(target_os = "linux")]
        if admitted && let Some(identity) = &self.identity {
            return identity.admits(peer.process).await;
        }
        admitted
    }

    #[cfg(target_os = "linux")]
    pub(super) fn bound(&self, identity: super::link_identity::LinkIdentity) -> Self {
        Self {
            identity: Some(identity),
            ..self.clone()
        }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn is_bound(&self) -> bool {
        self.identity.is_some()
    }

    async fn exchange<T>(
        &self,
        (call, signature): (Call<'_>, Option<String>),
        read_ok: impl FnOnce(u16, &[u8]) -> Option<T>,
    ) -> Answer<T> {
        // The Host is not the socket: the hub's link-mode guard requires a loopback Host.
        let mut request = Request::post(format!("/{}", call.route))
            .header(HOST, "127.0.0.1")
            .header(CONTENT_TYPE, "application/json");
        if call.route == "work/v1/commands" {
            request = request.header("x-anima-native-files", "1");
        }
        if call.route == "daemon/v1/push" {
            request = request
                .header("x-anima-estimate", "1")
                .header("x-anima-storage", "1");
        }
        if let Some(token) = call.bearer {
            request = request.header(AUTHORIZATION, format!("Bearer {}", token.expose()));
        }
        if let Some(signature) = signature {
            request = request.header(HEADER, signature);
        }
        let Ok(request) = request.body(Full::new(Bytes::from_owner(call.body))) else {
            return Answer::Failed(Cause::Unreadable);
        };
        self.deliver(request, (call.ok, call.response_limit), read_ok)
            .await
    }

    /// Sends `request` on a kept connection when one waits, else on a new one. Only a request
    /// that a kept connection gave back unwritten goes on a second connection: a written request
    /// is never sent twice.
    async fn deliver<T>(
        &self,
        mut request: Request<Full<Bytes>>,
        bounds: (&[u16], usize),
        read_ok: impl FnOnce(u16, &[u8]) -> Option<T>,
    ) -> Answer<T> {
        if let Some(mut open) = self.kept().await {
            match open.sender.try_send_request(request).await {
                Ok(response) => return self.answered((open, Ok(response)), bounds, read_ok).await,
                Err(mut error) => match error.take_message() {
                    Some(unwritten) => request = unwritten,
                    None => return Answer::Failed(Cause::Network),
                },
            }
        }
        let mut open = match self.open().await {
            Ok(open) => open,
            Err(cause) => return Answer::Failed(cause),
        };
        let sent = open.sender.send_request(request).await;
        self.answered((open, sent), bounds, read_ok).await
    }

    async fn kept(&self) -> Option<kept::Open> {
        while let Some(mut open) = kept::take(&self.socket, &self.expected, Instant::now()) {
            if open.sender.ready().await.is_ok() && self.admits(open.peer).await {
                return Some(open);
            }
        }
        None
    }

    async fn open(&self) -> Result<kept::Open, Cause> {
        let stream = self.connect().await?;
        let peer = peer(&stream)?;
        let (sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .map_err(|_| Cause::Network)?;
        let driver = Connection(tokio::spawn(connection).abort_handle());
        Ok(kept::Open {
            sender,
            peer,
            _driver: driver,
        })
    }

    /// Reads the answer; the connection waits for the next request when the hub keeps it alive
    /// and the answer was read to its end (a refusal or a status included).
    async fn answered<T>(
        &self,
        (open, sent): (
            kept::Open,
            hyper::Result<hyper::Response<hyper::body::Incoming>>,
        ),
        (ok, limit): (&[u16], usize),
        read_ok: impl FnOnce(u16, &[u8]) -> Option<T>,
    ) -> Answer<T> {
        let until = sent
            .as_ref()
            .ok()
            .and_then(|response| kept::until(response.headers(), Instant::now()));
        let answer = read(sent, ok, limit, read_ok).await;
        let whole = !matches!(answer, Answer::Failed(Cause::Network | Cause::Unreadable));
        if let Some(until) = until
            && whole
        {
            kept::keep(&self.socket, &self.expected, open, until);
        }
        answer
    }

    /// Sends `request` with a body of any kind on a connection of its own (the artifact upload,
    /// which only Linux builds).
    #[cfg(target_os = "linux")]
    pub(super) async fn send<T, B>(
        &self,
        request: Request<B>,
        (ok, limit): (&[u16], usize),
        read_ok: impl FnOnce(u16, &[u8]) -> Option<T>,
    ) -> Answer<T>
    where
        B: hyper::body::Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let stream = match self.connect().await {
            Ok(stream) => stream,
            Err(cause) => return Answer::Failed(cause),
        };
        let Ok((mut sender, connection)) =
            hyper::client::conn::http1::handshake(TokioIo::new(stream)).await
        else {
            return Answer::Failed(Cause::Network);
        };
        let _driver = Connection(tokio::spawn(connection).abort_handle());
        read(sender.send_request(request).await, ok, limit, read_ok).await
    }
}

struct Connection(tokio::task::AbortHandle);

impl Drop for Connection {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub(super) async fn checked(socket: &Path, expected: &Expected) -> Result<UnixStream, Cause> {
    let stream = UnixStream::connect(socket)
        .await
        .map_err(|_| Cause::Network)?;
    expected
        .admit(peer(&stream)?)
        .await
        .map_err(|error| match error {
            PeerError::SignatureTimeout => Cause::LinkUnchecked,
            _ => Cause::NotTheLink,
        })?;
    Ok(stream)
}

fn peer(stream: &UnixStream) -> Result<Peer, Cause> {
    let credentials = stream.peer_cred().map_err(|_| Cause::NotTheLink)?;
    Ok(Peer {
        user: credentials.uid(),
        process: credentials.pid(),
    })
}

async fn read<T>(
    sent: hyper::Result<hyper::Response<hyper::body::Incoming>>,
    ok: &[u16],
    limit: usize,
    read_ok: impl FnOnce(u16, &[u8]) -> Option<T>,
) -> Answer<T> {
    let Ok(response) = sent else {
        return Answer::Failed(Cause::Network);
    };
    super::observe_date(response.headers());
    let status = response.status().as_u16();
    let mut incoming = response.into_body();
    let mut bytes = Body::bounded(limit + 1);
    while !bytes.is_full() {
        match incoming.frame().await {
            Some(Ok(frame)) => {
                if let Ok(chunk) = frame.into_data() {
                    bytes.add(&chunk);
                }
            }
            Some(Err(_)) => return Answer::Failed(Cause::Network),
            None => break,
        }
    }
    if bytes.is_full() {
        return Answer::Failed(Cause::Unreadable);
    }
    if ok.contains(&status) {
        return read_ok(status, bytes.bytes())
            .map_or(Answer::Failed(Cause::Unreadable), Answer::Accepted);
    }
    answer(status, bytes.bytes(), ok[0], |_| None)
}
