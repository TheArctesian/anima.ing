//! The two update routes of K8 Section 8.3: the release record of a version, and the file of the
//! daemon that it names. The file goes to the caller's sink as its bytes arrive, never whole in
//! memory; its request holds the turn of the device for at most 10 minutes. Nothing is logged here.

use bytes::Bytes;
use daemon_core::device_key::HEADER;
use daemon_core::wire::{DaemonToken, MAX_RECORD_BYTES, ReleaseRecord, UpdateRequest};
use http_body_util::{BodyExt as _, Full};
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HOST};
use hyper_util::rt::TokioIo;
use std::time::Duration;

use super::answer::{Answer, Cause, answer};
use super::body::Body;
use super::exchange::signature;
use super::{Call, HubClient, body, cause, json, read_json, turns};

const RECORD_ROUTE: &str = "daemon/v1/update/record";
const FILE_ROUTE: &str = "daemon/v1/update/file";

/// The deadline of the answer of the file route (K8 Section 8.3).
pub const FILE_DEADLINE: Duration = Duration::from_mins(10);

/// Room for the base64 of the largest record, its signature and the JSON around them.
const RECORD_ANSWER_LIMIT: usize = MAX_RECORD_BYTES / 3 * 4 + 8 * 1024;

/// Takes the bytes of the file as they arrive; `false` stops the read.
pub type Sink<'a> = dyn FnMut(&[u8]) -> bool + Send + 'a;

impl HubClient {
    /// `POST /daemon/v1/update/record`: the record of `asked` as bytes, and its signature.
    pub async fn update_record(
        &self,
        token: &DaemonToken,
        asked: &UpdateRequest,
    ) -> Answer<ReleaseRecord> {
        let call = Call {
            route: RECORD_ROUTE,
            bearer: Some(token),
            body: json(asked),
            response_limit: RECORD_ANSWER_LIMIT,
            ok: &[200],
        };
        self.post(call, |_, body| read_json(body)).await
    }

    /// `POST /daemon/v1/update/file`: the bytes of the daemon file of `asked`, to `sink`.
    /// `Accepted` means that the answer was a 200 that ended; the caller checks the bytes.
    pub async fn update_file(
        &self,
        token: &DaemonToken,
        asked: &UpdateRequest,
        sink: &mut Sink<'_>,
    ) -> Answer<()> {
        let call = Call {
            route: FILE_ROUTE,
            bearer: Some(token),
            body: json(asked),
            response_limit: body::LIMIT,
            ok: &[200],
        };
        let exchange = async {
            let _turn = match turns::for_call(&call) {
                Some(turn) => Some(turn.lock_owned().await),
                None => None,
            };
            let signed = match signature(&call).await {
                Ok(signed) => signed,
                Err(cause) => return Answer::Failed(cause),
            };
            if self.local.is_some() {
                self.file_on_link((call, signed), sink).await
            } else {
                self.file_over_https((call, signed), sink).await
            }
        };
        tokio::time::timeout(FILE_DEADLINE, exchange)
            .await
            .unwrap_or(Answer::Failed(Cause::Timeout))
    }

    async fn file_over_https(
        &self,
        (call, signed): (Call<'_>, Option<String>),
        sink: &mut Sink<'_>,
    ) -> Answer<()> {
        let Ok(url) = self.base.join(call.route) else {
            return Answer::Failed(Cause::Unreadable);
        };
        let mut request = self
            .http
            .post(url)
            .timeout(FILE_DEADLINE)
            .header("content-type", "application/json")
            .body(Bytes::from_owner(call.body));
        if let Some(token) = call.bearer {
            request = request.bearer_auth(token.expose());
        }
        if let Some(signed) = signed {
            request = request.header(HEADER, signed);
        }
        let mut response = match request.send().await {
            Ok(response) => response,
            Err(error) => return Answer::Failed(cause(&error)),
        };
        super::observe_date(response.headers());
        let status = response.status().as_u16();
        if status != 200 {
            let mut bytes = Body::new();
            while !bytes.is_full() {
                match response.chunk().await {
                    Ok(Some(chunk)) => bytes.add(&chunk),
                    Ok(None) => break,
                    Err(error) => return Answer::Failed(cause(&error)),
                }
            }
            return answer(status, bytes.bytes(), 200, |_| None);
        }
        loop {
            match response.chunk().await {
                Ok(Some(chunk)) if sink(&chunk) => {}
                Ok(Some(_)) => return Answer::Failed(Cause::Unreadable),
                Ok(None) => return Answer::Accepted(()),
                Err(error) => return Answer::Failed(cause(&error)),
            }
        }
    }

    async fn file_on_link(
        &self,
        (call, signed): (Call<'_>, Option<String>),
        sink: &mut Sink<'_>,
    ) -> Answer<()> {
        let Some(local) = &self.local else {
            return Answer::Failed(Cause::Network);
        };
        let mut request = hyper::Request::post(format!("/{}", call.route))
            .header(HOST, "127.0.0.1")
            .header(CONTENT_TYPE, "application/json");
        if let Some(token) = call.bearer {
            request = request.header(AUTHORIZATION, format!("Bearer {}", token.expose()));
        }
        if let Some(signed) = signed {
            request = request.header(HEADER, signed);
        }
        let Ok(request) = request.body(Full::new(Bytes::from_owner(call.body))) else {
            return Answer::Failed(Cause::Unreadable);
        };
        let stream = match local.connect().await {
            Ok(stream) => stream,
            Err(cause) => return Answer::Failed(cause),
        };
        let Ok((mut sender, connection)) =
            hyper::client::conn::http1::handshake(TokioIo::new(stream)).await
        else {
            return Answer::Failed(Cause::Network);
        };
        let driver = tokio::spawn(connection);
        let read = read_file(sender.send_request(request).await, sink).await;
        driver.abort();
        read
    }
}

async fn read_file(
    sent: hyper::Result<hyper::Response<hyper::body::Incoming>>,
    sink: &mut Sink<'_>,
) -> Answer<()> {
    let Ok(response) = sent else {
        return Answer::Failed(Cause::Network);
    };
    super::observe_date(response.headers());
    let status = response.status().as_u16();
    let mut incoming = response.into_body();
    if status != 200 {
        let mut bytes = Body::new();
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
        return answer(status, bytes.bytes(), 200, |_| None);
    }
    loop {
        match incoming.frame().await {
            Some(Ok(frame)) => {
                if let Ok(chunk) = frame.into_data()
                    && !sink(&chunk)
                {
                    return Answer::Failed(Cause::Unreadable);
                }
            }
            Some(Err(_)) => return Answer::Failed(Cause::Network),
            None => return Answer::Accepted(()),
        }
    }
}
