//! The copy of a sign-in for the hub (K8 Sections 14.3 and 14.5, TH206): the long request that
//! waits for a request of the person, and the one copy that answers it. The body of a copy can
//! hold the login file: it goes only to the hub, in a buffer that never moves and is wiped when it
//! is dropped, and nothing here logs it (LOG-007).

use std::io::Write as _;

use daemon_core::wire::{
    DaemonToken, MAX_SIGN_IN_COPY, SignInCopy, SignInRequests, SignInRequestsPoll,
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    Call, HubClient,
    answer::{Answer, Cause},
    json, read_json,
};

/// The route that the hub holds open for up to 25 seconds; it takes no turn of the ordinary
/// requests ([`turns`](super::turns)), so a push never waits for it.
pub(super) const REQUESTS: &str = "daemon/v1/sign-ins/requests";

/// Far more than one request of a UUID and a program word.
const REQUESTS_LIMIT: usize = 4 * 1024;

/// The JSON of `copy` in one buffer with room for the largest body, so it never moves.
fn body_of(copy: &SignInCopy) -> Option<Zeroizing<Vec<u8>>> {
    let mut body = Zeroizing::new(Vec::with_capacity(MAX_SIGN_IN_COPY + 1));
    serde_json::to_writer(&mut *body, copy).ok()?;
    body.flush().ok()?;
    (body.len() <= MAX_SIGN_IN_COPY).then_some(body)
}

impl HubClient {
    /// `POST /daemon/v1/sign-ins/requests`: `None` when no request came while the hub held it
    /// (`204`).
    pub async fn sign_in_requests(
        &self,
        token: &DaemonToken,
        device: Uuid,
    ) -> Answer<Option<SignInRequests>> {
        let call = Call {
            route: REQUESTS,
            bearer: Some(token),
            body: json(&SignInRequestsPoll { device }),
            response_limit: REQUESTS_LIMIT,
            ok: &[200, 204],
        };
        self.post(call, |status, body| match status {
            204 => Some(None),
            _ => read_json(body).map(Some),
        })
        .await
    }

    /// `POST /daemon/v1/sign-ins/copy`: `204` when the hub took the copy or no request waits for
    /// it. A body past the limit of the route is not sent.
    pub async fn send_sign_in_copy(&self, token: &DaemonToken, copy: &SignInCopy) -> Answer<()> {
        let Some(body) = body_of(copy) else {
            return Answer::Failed(Cause::Unreadable);
        };
        let call = Call {
            route: "daemon/v1/sign-ins/copy",
            bearer: Some(token),
            body,
            response_limit: super::body::LIMIT,
            ok: &[204],
        };
        self.post(call, |_, _| Some(())).await
    }
}
