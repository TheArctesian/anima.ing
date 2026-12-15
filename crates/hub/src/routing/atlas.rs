//! Browser map requests stay same-origin. The upstream receives only a validated public tile index.
use crate::{clock::Clock, fleet::access, schema};
use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::{Mutex, Semaphore};

const PLANET: &str = "https://tiles.openfreemap.org/planet";

struct Atlas {
    pool: sqlx::PgPool,
    clock: Arc<dyn Clock>,
    origin: access::PublicOrigin,
    client: reqwest::Client,
    version: Mutex<Option<(Instant, String)>>,
    slots: Semaphore,
}

pub(super) fn routes(deps: &schema::Dependencies, origin: &access::PublicOrigin) -> Router {
    let Ok(client) = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .build()
    else {
        return Router::new();
    };
    Router::new()
        .route("/atlas/vector/{z}/{x}/{y}", post(tile))
        .with_state(Arc::new(Atlas {
            pool: deps.pool.clone(),
            clock: deps.clock.clone(),
            origin: origin.clone(),
            client,
            version: Mutex::new(None),
            slots: Semaphore::new(48),
        }))
}

fn version(json: &serde_json::Value) -> Option<String> {
    let part = json["tiles"][0]
        .as_str()?
        .strip_prefix(PLANET)?
        .strip_prefix('/')?
        .strip_suffix("/{z}/{x}/{y}.pbf")?;
    (!part.is_empty()
        && part.len() <= 64
        && part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
    .then(|| part.to_owned())
}

async fn fetch(client: &reqwest::Client, url: &str) -> Option<Vec<u8>> {
    let mut response = client
        .get(url)
        .header("accept-encoding", "identity")
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if data.len() + chunk.len() > 4 * 1024 * 1024 {
            return None;
        }
        data.extend_from_slice(&chunk);
    }
    Some(data)
}

impl Atlas {
    async fn release(&self) -> Option<String> {
        let mut value = self.version.lock().await;
        if let Some((time, id)) = value.as_ref()
            && time.elapsed() < Duration::from_secs(3600)
        {
            return Some(id.clone());
        }
        let json = serde_json::from_slice(&fetch(&self.client, PLANET).await?).ok()?;
        let id = version(&json)?;
        *value = Some((Instant::now(), id.clone()));
        Some(id)
    }
}

async fn tile(
    State(state): State<Arc<Atlas>>,
    Path((z, x, y)): Path<(u8, u32, u32)>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    if z > 14 || x >= 1 << z || y >= 1 << z {
        return Err(StatusCode::BAD_REQUEST);
    }
    let from = access::SameOrigin::of(&headers, &state.origin).ok_or(StatusCode::FORBIDDEN)?;
    let person = access::identify(&state.pool, &headers, Some(&from), state.clock.now())
        .await
        .ok()
        .flatten()
        .is_some_and(|identity| identity.is_person_in_browser());
    if !person {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let _permit = state
        .slots
        .try_acquire()
        .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
    let id = state.release().await.ok_or(StatusCode::BAD_GATEWAY)?;
    let data = fetch(&state.client, &format!("{PLANET}/{id}/{z}/{x}/{y}.pbf"))
        .await
        .ok_or(StatusCode::BAD_GATEWAY)?;
    let gzip = data.starts_with(&[31, 139]);
    let mut response = (
        [
            ("content-type", "application/vnd.mapbox-vector-tile"),
            ("cache-control", "private, max-age=86400"),
        ],
        data,
    )
        .into_response();
    if gzip {
        response.headers_mut().insert(
            "content-encoding",
            axum::http::HeaderValue::from_static("gzip"),
        );
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn device_map_relay_rejects_invalid_tiles_and_anonymous_requests() {
        let origin = "https://hub.example";
        let state = Arc::new(Atlas {
            pool: sqlx::postgres::PgPoolOptions::new()
                .connect_lazy("postgres://localhost")
                .unwrap(),
            clock: Arc::new(crate::clock::SystemClock),
            origin: access::PublicOrigin::new(origin.to_owned()),
            client: reqwest::Client::new(),
            version: Mutex::new(None),
            slots: Semaphore::new(1),
        });
        for (coord, from, status) in [
            ((15, 0, 0), origin, StatusCode::BAD_REQUEST),
            ((1, 2, 1), origin, StatusCode::BAD_REQUEST),
            (
                (1, 1, 1),
                "https://untrusted.example",
                StatusCode::FORBIDDEN,
            ),
            ((1, 1, 1), origin, StatusCode::UNAUTHORIZED),
        ] {
            let mut headers = HeaderMap::new();
            headers.insert("origin", from.parse().unwrap());
            assert_eq!(
                tile(State(state.clone()), Path(coord), headers)
                    .await
                    .unwrap_err(),
                status
            );
        }
    }

    #[test]
    fn device_map_relay_restricts_catalogue() {
        for (id, valid) in [
            ("2026_01_pt", true),
            ("../other", false),
            ("a?b", false),
            ("", false),
        ] {
            let url = format!("{PLANET}/{id}/{{z}}/{{x}}/{{y}}.pbf");
            assert_eq!(
                version(&serde_json::json!({"tiles":[url]})).is_some(),
                valid
            );
        }
    }
}
