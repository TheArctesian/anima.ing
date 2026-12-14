//! An offer is useful only to the reciprocal, signed device on the same site.
use super::{
    Body, ClientAddr, DaemonState, DateTime, DeviceId, HeaderMap, IntoResponse, IpAddr, Request,
    Response, Route, Router, State, StatusCode, Stop, Turn, Utc, asked, busy, client_of, post,
    unmounted, within,
};
use crate::fleet::{compute::policy, devices};
use daemon_core::model_work::memory::pool::{Lease, Offer, RELEASE, TTL};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

const PATH: &str = "/work/v1/model-pool";
type Offers = HashMap<DeviceId, (Offer, DateTime<Utc>)>;
#[derive(Default, Clone)]
struct Book(Arc<Mutex<Offers>>);

pub(super) fn routes() -> Router<DaemonState> {
    Router::new()
        .route(PATH, post(exchange))
        .layer(axum::Extension(Book::default()))
}

async fn exchange(
    State(state): State<DaemonState>,
    axum::Extension(book): axum::Extension<Book>,
    request: Request,
) -> Response {
    within(state.deadlines.answer, async move {
        served!(state, request, Route::WorkClaim, paired, book)
    })
    .await
}

async fn paired(
    state: &DaemonState,
    request: (&HeaderMap, Body),
    (address, _, book): (Turn<IpAddr>, ClientAddr, Book),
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
    let ids = [a.device, DeviceId::from(a.body.peer)];
    let Some(share) = authorized(state, ids, now).await? else {
        book.0.lock().map_err(|_| Stop::Busy)?.remove(&a.device);
        return Ok(empty);
    };
    let mut offers = book.0.lock().map_err(|_| Stop::Busy)?;
    Ok(
        pair(&mut offers, a.device, a.body, now).map_or(empty, |certificate| {
            axum::Json(Lease { certificate, share }).into_response()
        }),
    )
}

async fn authorized(
    state: &DaemonState,
    ids: [DeviceId; 2],
    now: DateTime<Utc>,
) -> Result<Option<u8>, Stop> {
    if ids[0] == ids[1] {
        return Ok(None);
    }
    let a = devices::get(&state.db, ids[0])
        .await
        .map_err(|_| Stop::Busy)?;
    let b = devices::get(&state.db, ids[1])
        .await
        .map_err(|_| Stop::Busy)?;
    if a.site != b.site || a.maintenance || b.maintenance {
        return Ok(None);
    }
    let policies = policy::statuses(&state.db, &ids, now)
        .await
        .map_err(|_| Stop::Busy)?;
    if policies.len() != 2
        || policies
            .iter()
            .any(|s| s.verdict.is_err() || s.policy.memory_share == 0)
    {
        return Ok(None);
    }
    Ok(policies.first().map(|s| s.policy.memory_share))
}

fn pair(
    offers: &mut Offers,
    device: DeviceId,
    offer: Offer,
    now: DateTime<Utc>,
) -> Option<Vec<u8>> {
    offers.retain(|_, (_, time)| (0..TTL.cast_signed()).contains(&(now - *time).num_seconds()));
    let peer = DeviceId::from(offer.peer);
    let role = offer.worker;
    offers.insert(device, (offer, now));
    let (other, _) = offers.get(&peer)?;
    (other.worker != role && DeviceId::from(other.peer) == device)
        .then(|| other.certificate.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reciprocal_peer_opposite_role_and_fresh_offer_required() {
        let mut entries = Offers::new();
        let now = Utc::now();
        let [a, b, c] = [1, 2, 3].map(uuid::Uuid::from_u128);
        let offer = |peer, worker| Offer {
            peer,
            worker,
            release: RELEASE.to_owned(),
            certificate: vec![7],
        };
        assert!(pair(&mut entries, a.into(), offer(b, true), now).is_none());
        assert!(pair(&mut entries, c.into(), offer(a, false), now).is_none());
        assert!(pair(&mut entries, b.into(), offer(a, true), now).is_none());
        assert_eq!(
            pair(&mut entries, b.into(), offer(a, false), now),
            Some(vec![7])
        );
        assert!(
            pair(
                &mut entries,
                b.into(),
                offer(a, false),
                now + chrono::Duration::seconds(30)
            )
            .is_none()
        );
    }
}
