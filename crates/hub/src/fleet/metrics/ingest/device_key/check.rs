//! The check of the header `Anima-Signature` (K10 Sections 15.5 and 15.6). Each failure gets the
//! one refusal `SIGNATURE_REFUSED`, which does not say which test failed.

use axum::http::HeaderMap;
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::device_key::{
    HEADER, Header, KeyId, NONCE_SECONDS, Request, Subject, WINDOW_SECONDS,
};
use daemon_core::wire::RefusalCode;

use super::super::{admission::Stop, routes::DaemonState};
use super::store;
use crate::ids::DeviceId;

/// What the signature of a request says of its device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet::metrics::ingest) enum Signed {
    /// Signed by the `confirmed` key of the device.
    Confirmed,
    /// The device has no `confirmed` key: it gets nothing that needs one (K10 Section 15.8).
    NoKey,
}

/// The signature of a request of `device` to the route `path`, whose token was checked: a
/// device with a `confirmed` key must sign with it, else the request is refused. It takes a
/// database turn of its own, so the caller must hold none.
///
/// # Errors
/// `SIGNATURE_REFUSED` for a device with a `confirmed` key and no valid signature; `Failed`
/// when the database cannot answer.
pub(in crate::fleet::metrics::ingest) async fn signed(
    state: &DaemonState,
    request: (&HeaderMap, Subject<'_>),
    (device, path): (DeviceId, &str),
    now: DateTime<Utc>,
) -> Result<Signed, Stop> {
    Ok(
        match verified(state, request, (device, ("POST", path)), now).await? {
            Some(_) => Signed::Confirmed,
            None => Signed::NoKey,
        },
    )
}

/// The identifier of the `confirmed` key that signed the request; `None` when the device has
/// no `confirmed` key.
pub(in crate::fleet::metrics::ingest) async fn verified(
    state: &DaemonState,
    (headers, subject): (&HeaderMap, Subject<'_>),
    (device, (method, path)): (DeviceId, (&str, &str)),
    now: DateTime<Utc>,
) -> Result<Option<KeyId>, Stop> {
    let failed = |error: sqlx::Error| Stop::Failed(error.into());
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    let Some(key) = store::confirmed(&state.db, device).await.map_err(failed)? else {
        return Ok(None);
    };
    let refused = Stop::Refused(RefusalCode::SignatureRefused, Some(device));
    let Some(header) = one_header(headers).and_then(Header::parse) else {
        return Err(refused);
    };
    if header.key != key.id() || (header.time - now).abs() > TimeDelta::seconds(WINDOW_SECONDS) {
        return Err(refused);
    }
    let (hub, _) = store::identity(&state.db).await.map_err(failed)?;
    let text = Request {
        hub,
        method,
        path,
        device: device.into(),
        time: header.time,
        nonce: &header.nonce,
        subject,
    }
    .text();
    if !key.verifies(&text, &header.signature) {
        return Err(refused);
    }
    let expires_at = now + TimeDelta::seconds(NONCE_SECONDS);
    if !store::take_nonce(&state.db, device, &header.nonce, (now, expires_at))
        .await
        .map_err(failed)?
    {
        return Err(refused);
    }
    store::touch(&state.db, device, now).await.map_err(failed)?;
    Ok(Some(key.id()))
}

/// As [`signed`], for a route that a device with no `confirmed` key may not use (K10 Section
/// 15.8): such a device is refused `SIGNATURE_REFUSED` too. The answer is the identifier of the
/// key that signed, for a write that must find it still `confirmed`.
///
/// # Errors
/// As [`signed`], and `SIGNATURE_REFUSED` for a device with no `confirmed` key.
pub(in crate::fleet::metrics::ingest) async fn required(
    state: &DaemonState,
    request: (&HeaderMap, Subject<'_>),
    (device, path): (DeviceId, &str),
    now: DateTime<Utc>,
) -> Result<KeyId, Stop> {
    required_as(state, request, (device, ("POST", path)), now).await
}

/// As [`required`], for a request of the method `method` to `path`: the `GET` of a checkpoint
/// signs an empty body (R-811).
///
/// # Errors
/// As [`required`].
pub(in crate::fleet::metrics::ingest) async fn required_as(
    state: &DaemonState,
    request: (&HeaderMap, Subject<'_>),
    (device, target): (DeviceId, (&str, &str)),
    now: DateTime<Utc>,
) -> Result<KeyId, Stop> {
    verified(state, request, (device, target), now)
        .await?
        .ok_or(Stop::Refused(RefusalCode::SignatureRefused, Some(device)))
}

/// The text of the one `Anima-Signature` header; `None` when it is missing, repeated or not
/// text.
fn one_header(headers: &HeaderMap) -> Option<&str> {
    let mut values = headers.get_all(HEADER).iter();
    let value = values.next()?;
    if values.next().is_some() {
        return None;
    }
    value.to_str().ok()
}
