//! An offer is useful only to the matched, signed device on the same site.
use super::{
    Body, ClientAddr, DaemonState, DateTime, HeaderMap, IntoResponse, IpAddr, Request, Response,
    Route, Router, State, StatusCode, Stop, Turn, Utc, asked, busy, client_of, post, unmounted,
    within,
};
use crate::work::jobs::PoolPolicy;
use daemon_core::model_work::memory::pool::{Offer, RELEASE};

const PATH: &str = "/work/v1/model-pool";

pub(super) fn routes() -> Router<DaemonState> {
    Router::new().route(PATH, post(exchange))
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
