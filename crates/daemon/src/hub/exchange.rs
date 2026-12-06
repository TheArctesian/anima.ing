//! One exchange of the client with the hub: the turn of its route, the signature of the device
//! key, one more try when the hub refuses the signature, and the time limit (K8 Sections 7 and
//! 12; K10 Section 15.6).

use bytes::Bytes;
use daemon_core::device_key::{HEADER, Subject};
use daemon_core::wire::RefusalCode;

use super::answer::{Answer, Cause, answer};
use super::body::Body;
use super::{Call, HubClient, cause, turns};
use crate::device_key::{CLOCK, SIGNER};

impl HubClient {
    /// Sends `call` once, and once more with a new time and nonce when the hub refuses its
    /// signature (K10 Section 15.6): the clock may have just been corrected by the hub's `Date`.
    pub(super) async fn post<T>(
        &self,
        call: Call<'_>,
        read_ok: impl Fn(u16, &[u8]) -> Option<T>,
    ) -> Answer<T> {
        let exchange = async {
            let _turn = match turns::for_call(&call) {
                Some(turn) => Some(turn.lock_owned().await),
                None => None,
            };
            let again = Call {
                body: call.body.clone(),
                ..call
            };
            let first = self.send(call, &read_ok).await;
            match first {
                (Answer::Refused(RefusalCode::SignatureRefused), true) => {
                    self.send(again, &read_ok).await.0
                }
                (answer, _) => answer,
            }
        };
        tokio::time::timeout(self.timeout, exchange)
            .await
            .unwrap_or(Answer::Failed(Cause::Timeout))
    }

    /// One exchange, and whether the request carried a signature.
    async fn send<T>(
        &self,
        call: Call<'_>,
        read_ok: impl FnOnce(u16, &[u8]) -> Option<T>,
    ) -> (Answer<T>, bool) {
        let signed = call.bearer.is_some() && SIGNER.current().is_some();
        if let Some(local) = &self.local {
            let signature = match signature(&call).await {
                Ok(signature) => signature,
                Err(cause) => return (Answer::Failed(cause), false),
            };
            return (local.post((call, signature), read_ok).await, signed);
        }
        let limit = call.response_limit + 1;
        (self.post_http(call, limit, read_ok).await, signed)
    }

    /// One exchange over HTTPS, signed when the process has a signing key.
    pub(super) async fn post_http<T>(
        &self,
        call: Call<'_>,
        limit: usize,
        read_ok: impl FnOnce(u16, &[u8]) -> Option<T>,
    ) -> Answer<T> {
        let Ok(url) = self.base.join(call.route) else {
            return Answer::Failed(Cause::Unreadable);
        };
        let signature = match signature(&call).await {
            Ok(signature) => signature,
            Err(cause) => return Answer::Failed(cause),
        };
        let mut request = self
            .http
            .post(url)
            .header("content-type", "application/json")
            // The request owns the body as `Bytes`, so the one copy is wiped when the last
            // reference to it drops, and no other copy is made by the daemon. (hyper and rustls
            // copy the request body into their own buffers, which are not wiped: a known
            // remainder, as for the answer in `body`.)
            .body(Bytes::from_owner(call.body));
        if let Some(token) = call.bearer {
            request = request.bearer_auth(token.expose());
        }
        if let Some(signature) = signature {
            request = request.header(HEADER, signature);
        }
        let mut response = match request.send().await {
            Ok(response) => response,
            Err(error) => return Answer::Failed(cause(&error)),
        };
        observe_date(response.headers());
        let status = response.status().as_u16();
        let mut bytes = Body::bounded(limit);
        while !bytes.is_full() {
            match response.chunk().await {
                Ok(Some(chunk)) => bytes.add(&chunk),
                Ok(None) => break,
                Err(error) => return Answer::Failed(cause(&error)),
            }
        }
        if bytes.is_full() {
            return Answer::Failed(Cause::Unreadable);
        }
        if call.ok.contains(&status) {
            let read = read_ok(status, bytes.bytes());
            return read.map_or(Answer::Failed(Cause::Unreadable), Answer::Accepted);
        }
        // Not a success status, so the reader of a success is never called.
        answer(status, bytes.bytes(), call.ok[0], |_| None)
    }
}

/// The header `Anima-Signature` of a call with a bearer, when the process has a signing key
/// (K8 Section 12): the enrolment and a daemon with no key send none. A key of the TPM signs
/// off the async threads.
async fn signature(call: &Call<'_>) -> Result<Option<String>, Cause> {
    let (Some(_), Some(signing)) = (call.bearer, SIGNER.current()) else {
        return Ok(None);
    };
    let path = format!("/{}", call.route);
    let body = call.body.clone();
    let signed = tokio::task::spawn_blocking(move || {
        signing.header(&path, Subject::Body(&body), CLOCK.now())
    })
    .await;
    match signed {
        Ok(Ok(header)) => Ok(Some(header)),
        _ => Err(Cause::Unsigned),
    }
}

/// Takes the `Date` of an answer of the hub, so the next signed time is the hub's (K10
/// Section 15.6).
pub(crate) fn observe_date(headers: &reqwest::header::HeaderMap) {
    if let Some(date) = headers
        .get(reqwest::header::DATE)
        .and_then(|date| date.to_str().ok())
    {
        CLOCK.observe(date, chrono::Utc::now());
    }
}
