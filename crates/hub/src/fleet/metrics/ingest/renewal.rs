//! Renewal: a daemon swaps its token for a new one before it expires (K8 Section 5, MET-013),
//! and gives the key that goes with the new token (K10 Section 15.7).

use std::net::IpAddr;

use axum::{body::Body, extract::Request, http::HeaderMap, http::StatusCode, response::Response};
use chrono::{DateTime, Utc};
use daemon_core::device_key::{KeyId, Proof, Subject};
use daemon_core::wire::{DaemonToken, KeyOffer, RefusalCode, RenewRequest, Renewed};
use sqlx::PgPool;

use super::{
    Error, TOKEN_LIFETIME,
    admission::{Admitted, Stop, admit},
    credential, device_key,
    refusals::{self, Route},
    routes::{BODY_LIMIT, DaemonState, busy, client_of, new_token, read_body, unmounted},
    store,
    turns::Turn,
};
use crate::{fleet::events::ClientAddr, ids::DeviceId};

/// The path of the renewal, as its signature names it (K10 Section 15.5).
pub(super) const PATH: &str = "/daemon/v1/renew";

/// What a renewal did.
pub(super) enum Renewal {
    Renewed(Renewed),
    /// `current` is no longer the device's usable token: revoked, or replaced by a new
    /// enrolment after it was checked.
    TokenGone,
    /// The key is one that the device gave before, other than the next key itself.
    KeyKnown,
    /// The key that signed the renewal is no longer `confirmed`: a person confirmed a
    /// different key or removed it after the check of the signature.
    SignerGone,
}

/// Stores `next` beside `current` as the device's renewed token, usable for 365 days from
/// `now`, replacing an unused renewed token, so a lost answer costs nothing; `key` goes beside
/// it in the same transaction. `current` keeps working until `next` is first used. `signer`,
/// the key that signed the renewal, must still be the `confirmed` key when the write holds the
/// row of the daemon.
///
/// # Errors
/// `Database` when the write fails.
pub(super) async fn renew(
    db: &PgPool,
    (current, next): (&DaemonToken, DaemonToken),
    (key, signer): (Option<(DeviceId, &KeyOffer, IpAddr)>, Option<&KeyId>),
    now: DateTime<Utc>,
) -> Result<Renewal, Error> {
    let expires_at = now + TOKEN_LIFETIME;
    let mut tx = db.begin().await?;
    let Some(device) =
        store::set_next(&mut tx, current.hash(), next.hash(), (now, expires_at)).await?
    else {
        return Ok(Renewal::TokenGone);
    };
    if let Some(signer) = signer
        && !device_key::store::still_confirmed(&mut tx, device, signer).await?
    {
        return Ok(Renewal::SignerGone);
    }
    if let Some((asked, key, address)) = key {
        if asked != device {
            return Ok(Renewal::TokenGone);
        }
        if !device_key::store::set_next(&mut tx, device, key, (Some(address), now)).await? {
            return Ok(Renewal::KeyKnown);
        }
    }
    tx.commit().await?;
    Ok(Renewal::Renewed(Renewed {
        token: next,
        expires_at,
    }))
}

/// Stores a renewed token for the holder of the bearer token (K8 Section 5). The bearer is
/// checked before the body is read.
pub(super) async fn serve_renew(state: DaemonState, request: Request) -> Response {
    let Some(client) = client_of(&request) else {
        return unmounted();
    };
    let now = state.clock.now();
    let Some(address) = state.turns.address(client.0) else {
        return busy();
    };
    let (parts, body) = request.into_parts();
    match renewed(&state, (&parts.headers, body), (address, client), now).await {
        Ok(renewed) => refusals::json(StatusCode::OK, &renewed),
        Err(stop) => state.stopped(stop, (Route::Renew, client), now).await,
    }
}

async fn renewed(
    state: &DaemonState,
    (headers, body): (&HeaderMap, Body),
    (address, client): (Turn<IpAddr>, ClientAddr),
    now: DateTime<Utc>,
) -> Result<Renewed, Stop> {
    let current =
        credential::bearer(headers).ok_or(Stop::Refused(RefusalCode::TokenRefused, None))?;
    // A device switched away from the daemon renews nothing (CR-18), as it pushes nothing.
    let Admitted {
        device,
        turn: _turn,
        ..
    } = admit(state, &current, address, now).await?;
    let refused = |code| Stop::Refused(code, Some(device));
    let body = read_body(state, headers, body, BODY_LIMIT)
        .await
        .map_err(refused)?;
    // The renewal needs the signature of the current key (K10 Sections 15.7 and 15.8).
    let signer =
        device_key::required(state, (headers, Subject::Body(&body)), (device, PATH), now).await?;
    let asked = renew_request(&body).ok_or_else(|| refused(RefusalCode::Malformed))?;
    let key = asked.key.as_ref();
    if let Some(key) = key {
        let (hub, _) = {
            let _request = state.turns.request().await.ok_or(Stop::Busy)?;
            device_key::store::identity(&state.db)
                .await
                .map_err(|error| Stop::Failed(error.into()))?
        };
        if !key.proves(&Proof::Renew {
            device: device.into(),
            hub,
        }) {
            return Err(refused(RefusalCode::SignatureRefused));
        }
    }
    let next = new_token().map_err(Stop::Failed)?;
    let _request = state.turns.request().await.ok_or(Stop::Busy)?;
    let key = key.map(|key| (device, key, client.0));
    match renew(&state.db, (&current, next), (key, Some(&signer)), now).await {
        Ok(Renewal::Renewed(renewed)) => Ok(renewed),
        Ok(Renewal::TokenGone) => Err(refused(RefusalCode::TokenRefused)),
        Ok(Renewal::KeyKnown) => Err(refused(RefusalCode::Malformed)),
        Ok(Renewal::SignerGone) => Err(refused(RefusalCode::SignatureRefused)),
        Err(error) => Err(Stop::Failed(error)),
    }
}

/// Whether the body is a JSON object, as `{}` with members the hub ignores (K8 Section 5).
fn renew_request(body: &[u8]) -> Option<RenewRequest> {
    if !body.trim_ascii_start().starts_with(b"{") {
        return None;
    }
    serde_json::from_slice::<RenewRequest>(body).ok()
}
