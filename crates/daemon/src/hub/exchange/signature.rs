//! The signature of the device key on a call and the hub's `Date` that sets its time (K8
//! Section 12; K10 Section 15.6).

use daemon_core::device_key::Subject;

use super::super::Call;
use super::super::answer::Cause;
use crate::device_key::{CLOCK, SIGNER};

/// The header `Anima-Signature` of a call with a bearer, when the process has a signing key
/// (K8 Section 12): the enrolment and a daemon with no key send none. A key of the TPM signs
/// off the async threads.
pub(in crate::hub) async fn signature(call: &Call<'_>) -> Result<Option<String>, Cause> {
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
