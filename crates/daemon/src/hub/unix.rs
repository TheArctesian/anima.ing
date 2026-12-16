//! Nothing is written to the `anima-link` socket before its peer passes [`super::peer`].
use super::{
    Call,
    answer::{Answer, Cause, answer},
    body::Body,
    peer::{Expected, Peer},
};
use bytes::Bytes;
use daemon_core::device_key::HEADER;
use http_body_util::{BodyExt as _, Full};
use hyper::{
    Request,
    body::Body as HttpBody,
    header::{AUTHORIZATION, CONTENT_TYPE, HOST},
};
use hyper_util::rt::TokioIo;
use std::{
    path::{Path, PathBuf},
    time::Duration,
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
            && !identity.admits(&stream).await
        {
            return Err(Cause::NotTheLink);
        }
        Ok(stream)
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
        self.send(request, (call.ok, call.response_limit), read_ok)
            .await
    }

    pub(super) async fn send<T, B>(
        &self,
        request: Request<B>,
        (ok, limit): (&[u16], usize),
        read_ok: impl FnOnce(u16, &[u8]) -> Option<T>,
    ) -> Answer<T>
    where
        B: HttpBody<Data = Bytes> + Send + 'static,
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
    let credentials = stream.peer_cred().map_err(|_| Cause::NotTheLink)?;
    let peer = Peer {
        user: credentials.uid(),
        process: credentials.pid(),
    };
    expected.admit(peer).await.map_err(|_| Cause::NotTheLink)?;
    Ok(stream)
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
