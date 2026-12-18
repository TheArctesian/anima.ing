//! One approximate observation for a requesting enrollment. No device credentials go to IP Guide.
#[cfg(unix)]
mod cloud;
pub mod physical;
pub mod proximity;
mod witness;

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{LocationFix, LocationReport, LocationSource};
use std::time::Duration;
use tokio::sync::watch;
pub use witness::Witness;

/// Dropping this state cancels any pending request. Keep one instance per enrollment.
#[derive(Default)]
pub struct Estimate {
    pending: Option<watch::Receiver<Option<LocationReport>>>,
    retry: Option<DateTime<Utc>>,
}

impl Estimate {
    /// Return the same fix until a successful push or expiry.
    #[must_use]
    pub fn report(&self, now: DateTime<Utc>) -> Option<LocationReport> {
        (*self.pending.as_ref()?.borrow()).filter(|report| report.valid(now))
    }

    /// Act only on a successful authenticated metrics response.
    pub fn follow(&mut self, requested: Option<bool>, now: DateTime<Utc>) {
        self.schedule(requested, now, estimate());
    }

    fn schedule(
        &mut self,
        requested: Option<bool>,
        now: DateTime<Utc>,
        lookup: impl Future<Output = Option<LocationFix>> + Send + 'static,
    ) {
        if requested != Some(true) {
            *self = Self::default();
            return;
        }
        if self.retry.is_some_and(|next| now < next) || self.report(now).is_some() {
            return;
        }
        let (tx, rx) = watch::channel(None);
        self.pending = Some(rx);
        self.retry = Some(now + TimeDelta::minutes(1));
        tokio::spawn(async move {
            let fix = tokio::select! {
                () = tx.closed() => return,
                result = lookup => result,
            };
            if fix.is_some() {
                tx.send_replace(Some(LocationReport {
                    at: Utc::now(),
                    fix,
                }));
            }
        });
    }
}

async fn estimate() -> Option<LocationFix> {
    #[cfg(unix)]
    if std::env::var("ANIMA_LOCATION_CLOUD").as_deref() != Ok("0")
        && let Some(fix) = cloud::discover().await
    {
        return Some(fix);
    }
    if std::env::var("ANIMA_LOCATION_NETWORK").as_deref() == Ok("0") {
        return None;
    }
    lookup().await
}

fn decode(bytes: &[u8]) -> Option<LocationFix> {
    let response: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let point = &response["location"];
    let fix = LocationFix {
        latitude: point["latitude"].as_f64()?,
        longitude: point["longitude"].as_f64()?,
        accuracy: if point["city"].is_string() {
            100_000.
        } else {
            1_000_000.
        },
        source: LocationSource::Network,
    };
    (fix.latitude.abs() <= 85. && fix.longitude.abs() <= 180.).then_some(fix)
}

async fn lookup() -> Option<LocationFix> {
    let mut response = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .ok()?
        .get("https://ip.guide/")
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len() + chunk.len() > 16384 {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    decode(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn device_map_estimate_requires_a_grant_and_clears_on_stop() {
        let mut state = Estimate::default();
        let now = Utc::now();
        state.follow(None, now);
        assert!(state.pending.is_none());
        let fix = decode(br#"{"location":{"latitude":35,"longitude":50}}"#);
        let report = LocationReport { at: now, fix };
        let (tx, rx) = watch::channel(Some(report));
        state.pending = Some(rx);
        assert_eq!(state.report(now), Some(report));
        assert_eq!(state.report(now + TimeDelta::minutes(5)), None);
        state.follow(Some(false), now);
        assert!(tx.is_closed());
        assert_eq!(state.report(now), None);
    }
    #[tokio::test]
    async fn device_map_default_estimate_retries_until_accepted() {
        let now = Utc::now();
        let mut state = Estimate::default();
        state.schedule(Some(true), now, async {
            decode(br#"{"location":{"latitude":35,"longitude":50}}"#)
        });
        state.pending.as_mut().unwrap().changed().await.unwrap();
        let report = state.report(now).unwrap();
        assert_eq!(report.fix.unwrap().source.label(), "network");
        state.schedule(Some(true), now + TimeDelta::minutes(1), async { None });
        assert_eq!(state.report(now + TimeDelta::minutes(1)), Some(report));
        state.follow(Some(false), now);
        assert_eq!(state.report(now), None);
    }
    #[test]
    fn device_map_background_sources() {
        assert!(decode(br#"{"location":{"latitude":100,"longitude":0}}"#).is_none());
        let fix = decode(br#"{"location":{"latitude":35,"longitude":50}}"#).unwrap();
        assert_eq!(fix.source.label(), "network");
        assert!(fix.accuracy >= 100_000.);
    }
}
