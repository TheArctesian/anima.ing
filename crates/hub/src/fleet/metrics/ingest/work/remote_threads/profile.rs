//! Authenticated daemon channel, never GraphQL. Recheck both enrollments
//! after the wait. A racing or repeated fetch cannot consume the grant twice.
use super::super::super::push::sign_ins::Copies;
use super::{
    DaemonState, Error, Holder, IntoResponse, Request, Response, State, StatusCode, Uuid, remote,
};
use axum::Extension;
use daemon_core::wire::SignInBytes;

pub(super) const PATH: &str = "/work/v1/thread-profile";

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Ask {
    launch: Uuid,
    check: bool,
}

struct Body(SignInBytes);
impl AsRef<[u8]> for Body {
    fn as_ref(&self) -> &[u8] {
        self.0.expose()
    }
}

pub(super) async fn serve(
    State(state): State<DaemonState>,
    Extension(copies): Extension<Copies>,
    inbound: Request,
) -> Response {
    let (holder, ask, _) = match super::request::<Ask>(&state, inbound, (PATH, 512)).await {
        Ok(request) => request,
        Err(error) => return error.into_response(),
    };
    let mut response = match send(&state, &holder, &ask, copies).await {
        Ok(Some(bytes)) => bytes::Bytes::from_owner(Body(bytes)).into_response(),
        Ok(None) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => super::response(&error),
    };
    response.headers_mut().insert(
        axum::http::header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("no-store"),
    );
    response
}

async fn send(
    state: &DaemonState,
    holder: &Holder,
    ask: &Ask,
    copies: Copies,
) -> Result<Option<SignInBytes>, Error> {
    let (mut tx, _) = holder.locked(state).await?;
    let owner = holder.owner(&mut tx).await?;
    let source = remote::profiles::permit(&mut tx, owner, ask.launch, ask.check).await?;
    tx.commit().await?;
    if ask.check {
        return Ok(None);
    }
    let bytes = copies
        .for_launch(source.0.into(), &source.1)
        .await
        .ok_or(Error::Refused("UNAVAILABLE"))?;
    let (mut tx, _) = holder.locked(state).await?;
    if holder.owner(&mut tx).await? != owner
        || remote::profiles::permit(&mut tx, owner, ask.launch, false).await? != source
    {
        return Err(Error::Refused("TOKEN_REFUSED"));
    }
    remote::profiles::consume(&mut tx, owner, ask.launch).await?;
    tx.commit().await?;
    Ok(Some(bytes))
}
