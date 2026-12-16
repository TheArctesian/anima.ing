//! A2s operator-only read. Never returns the archive or an installation capability.
use crate::work::projects::graphql::summary::Query;
use crate::{
    clock::Clock,
    fleet::access,
    schema,
    work::artifacts::{Error, Store},
};
use axum::{
    Json, Router,
    extract::{Request, State},
    http::{StatusCode, header},
    response::{IntoResponse as _, Response},
    routing::post,
};
use std::{sync::Arc, time::Duration};

#[derive(Clone)]
struct StorageCheck {
    db: sqlx::PgPool,
    clock: Arc<dyn Clock>,
    store: Store,
}

const PATH: &str = "/builds/v1/retained-summary";

pub(super) fn router(deps: &schema::Dependencies, store: Store) -> Router {
    Router::new()
        .route(PATH, post(handle))
        .with_state(StorageCheck {
            db: deps.pool.clone(),
            clock: deps.clock.clone(),
            store,
        })
}

async fn handle(State(check): State<StorageCheck>, request: Request) -> Response {
    match tokio::time::timeout(Duration::from_secs(30), inspect(&check, request)).await {
        Ok(Ok(response)) => response,
        Ok(Err(status)) => status.into_response(),
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

/// Include denials that occur before the handler, such as network checks.
pub(super) async fn private(request: Request, next: axum::middleware::Next) -> Response {
    if request.uri().path() != PATH {
        return next.run(request).await;
    }
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("private, no-store"),
    );
    response
}

async fn inspect(check: &StorageCheck, request: Request) -> Result<Response, StatusCode> {
    const BUSY: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
    const ABSENT: StatusCode = StatusCode::NOT_FOUND;
    let client = access::client_addr(request.extensions()).ok_or(StatusCode::FORBIDDEN)?;
    let identity = access::identify(&check.db, request.headers(), None, check.clock.now())
        .await
        .map_err(|_| BUSY)?
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        != Some("application/json")
    {
        return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    // Only a test router can insert this in-process barrier. No network header controls it.
    #[cfg(feature = "test-support")]
    let barrier = request
        .extensions()
        .get::<tokio::sync::mpsc::Sender<tokio::sync::oneshot::Sender<()>>>()
        .cloned();
    let bytes = axum::body::to_bytes(request.into_body(), 4096)
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let query: Query = serde_json::from_slice(&bytes).map_err(|_| StatusCode::BAD_REQUEST)?;
    let before = query
        .observe(&check.db, (&identity, client), check.clock.as_ref())
        .await?;
    let id = (before.device, query.job, query.attempt);
    let held = check
        .store
        .observation(id, before.architecture)
        .await
        .map_err(|error| storage_status(&error))?;
    #[cfg(feature = "test-support")]
    if let Some(barrier) = barrier {
        let (resume, wait) = tokio::sync::oneshot::channel();
        barrier.send(resume).await.map_err(|_| BUSY)?;
        wait.await.map_err(|_| BUSY)?;
    }
    let (lease, result) = held
        .finish()
        .await
        .map_err(|error| storage_status(&error))?;
    let after = query
        .observe(&check.db, (&identity, client), check.clock.as_ref())
        .await?;
    if before != after {
        return Err(ABSENT);
    }
    let response = Json(result).into_response();
    drop(lease);
    Ok(response)
}

fn storage_status(error: &Error) -> StatusCode {
    use std::io::ErrorKind::{InvalidData, InvalidInput, NotFound, UnexpectedEof};
    match error {
        Error::Io(NotFound | InvalidData | InvalidInput | UnexpectedEof) => StatusCode::NOT_FOUND,
        Error::Busy | Error::Capacity | Error::Io(_) => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::NOT_FOUND,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;
    #[test]
    fn a2s_distinguishes_transient_storage_failures() {
        for error in [
            Error::Busy,
            Error::Io(ErrorKind::Interrupted),
            Error::Io(ErrorKind::TimedOut),
        ] {
            assert_eq!(storage_status(&error), StatusCode::SERVICE_UNAVAILABLE);
        }
        for error in [
            Error::Image,
            Error::Conflict,
            Error::Io(ErrorKind::NotFound),
            Error::Io(ErrorKind::UnexpectedEof),
        ] {
            assert_eq!(storage_status(&error), StatusCode::NOT_FOUND);
        }
    }
}
