//! An offer is useful only to the matched, signed device on the same site.
use super::{
    Body, ClientAddr, DaemonState, DateTime, HeaderMap, IntoResponse, IpAddr, Request, Response,
    Route, Router, State, StatusCode, Stop, Turn, Utc, asked, busy, client_of, post, unmounted,
    within,
};
use crate::work::jobs::{LocalPolicy, PoolPolicy};
use daemon_core::model_work::memory::pool::{Offer, RELEASE};

const PATH: &str = "/work/v1/model-pool";

pub(super) fn routes() -> Router<DaemonState> {
    Router::new()
        .route(PATH, post(exchange))
        .route(PERMIT, post(renew))
}

async fn exchange(State(state): State<DaemonState>, request: Request) -> Response {
    let policy = request.extensions().get::<PoolPolicy>().copied();
    within(state.deadlines.answer, async move {
        served!(state, request, Route::WorkClaim, paired, policy)
    })
    .await
}

async fn paired(
    state: &DaemonState,
    request: (&HeaderMap, Body),
    (address, _, policy): (Turn<IpAddr>, ClientAddr, Option<PoolPolicy>),
    now: DateTime<Utc>,
) -> Result<Response, Stop> {
    let a = asked::<Offer>(state, request, address, (PATH, 8192, now)).await?;
    let empty = StatusCode::NO_CONTENT.into_response();
    if a.signer.is_none()
        || a.body.release != RELEASE
        || !(128..=1536).contains(&a.body.certificate.len())
    {
        return Ok(empty);
    }
    let _permit = state.turns.request().await.ok_or(Stop::Busy)?;
    let book = &state.feed.pools;
    let Some(policy) = policy else {
        return Ok(empty);
    };
    if a.body
        .endpoint
        .is_some_and(|addr| !a.body.worker || !addr.ip().is_private() || addr.port() < 1024)
    {
        return Ok(empty);
    }
    let Some((site, share)) = policy(&state.db, a.device, now)
        .await
        .map_err(|_| Stop::Busy)?
    else {
        book.remove(a.device);
        return Ok(empty);
    };
    let Some(peer) = book.offer((a.device, site), a.body, now) else {
        return Ok(empty);
    };
    if !policy(&state.db, peer, now)
        .await
        .map_err(|_| Stop::Busy)?
        .is_some_and(|(other, _)| other == site)
    {
        book.remove(peer);
        return Ok(empty);
    }
    Ok(book
        .lease([a.device, peer], site, share)
        .map_or(empty, |lease| axum::Json(lease).into_response()))
}

const PERMIT: &str = "/work/v1/model-permit";

async fn renew(State(state): State<DaemonState>, request: Request) -> Response {
    let policy = request.extensions().get::<LocalPolicy>().copied();
    within(state.deadlines.answer, async move {
        served!(state, request, Route::WorkClaim, permission, policy)
    })
    .await
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Permission {
    version: u8,
}

/// A local pin can return without another job. Apply the same work switch,
/// maintenance and capacity rules as a pool lease, without creating a pair. Version 2 gives the limits that the
/// daemon applies by itself for voice models, also while the hub is away (VOC-044).
async fn permission(
    state: &DaemonState,
    request: (&HeaderMap, Body),
    (address, _, policy): (Turn<IpAddr>, ClientAddr, Option<LocalPolicy>),
    now: DateTime<Utc>,
) -> Result<Response, Stop> {
    let a = asked::<Permission>(state, request, address, (PERMIT, 128, now)).await?;
    let Some(check) = policy.filter(|_| a.signer.is_some() && matches!(a.body.version, 1 | 2))
    else {
        return Ok(StatusCode::NO_CONTENT.into_response());
    };
    let _permit = state.turns.request().await.ok_or(Stop::Busy)?;
    if a.body.version == 2 {
        let standing = (check.standing)(&state.db, a.device)
            .await
            .map_err(|_| Stop::Busy)?;
        return Ok(axum::Json(standing).into_response());
    }
    let share = (check.share)(&state.db, a.device, now)
        .await
        .map_err(|_| Stop::Busy)?;
    Ok(match share {
        Some((_, share @ 1..=100)) => axum::Json(share).into_response(),
        _ => StatusCode::NO_CONTENT.into_response(),
    })
}
