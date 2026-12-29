//! One approximate observation for a requesting enrollment. No device credentials go to IP Guide.
#[cfg(unix)]
mod appliance;

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{LocationFix, LocationReport, LocationSource};
use std::time::Duration;
use tokio::sync::watch;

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
    if std::env::var("ANIMA_LOCATION_CLOUD").as_deref() != Ok("0")
        && let Some(fix) = cloud()
    {
        return Some(fix);
    }
    match std::env::var("ANIMA_LOCATION_NETWORK").as_deref() {
        Ok("0") => None,
        #[cfg(unix)]
        Ok("appliance") => appliance::estimate().await,
        _ => lookup().await,
    }
}

fn region(name: &str) -> Option<(f64, f64)> {
    Some(match name {
        "us-east-1" | "eastus" | "us-east4" => (39.04, -77.49),
        "us-east-2" | "eastus2" => (40.0, -83.0),
        "us-west-1" | "sfo2" | "sfo3" => (37.77, -122.42),
        "us-west-2" | "us-west1" | "westus2" => (45.6, -121.2),
        "us-central1" | "centralus" => (41.26, -95.86),
        "nyc1" | "nyc3" => (40.7, -74.0),
        "ca-central-1" | "northamerica-northeast1" => (45.5, -73.6),
        "eu-west-1" | "northeurope" => (53.35, -6.26),
        "eu-west-2" | "uksouth" | "lon1" | "europe-west2" => (51.5, -0.12),
        "eu-west-3" | "francecentral" | "europe-west9" => (48.86, 2.35),
        "eu-central-1" | "fra1" | "europe-west3" | "germanywestcentral" => (50.11, 8.68),
        "fsn1" => (50.48, 11.94),
        "nbg1" => (49.45, 11.08),
        "hel1" | "europe-north1" => (60.17, 24.94),
        "westeurope" | "ams3" | "europe-west4" => (52.37, 4.9),
        "ap-southeast-1" | "sgp1" | "asia-southeast1" | "southeastasia" => (1.35, 103.82),
        "ap-southeast-2" | "syd1" | "australiaeast" | "australia-southeast1" => (-33.87, 151.21),
        "ap-east-1" | "asia-east2" | "eastasia" => (22.32, 114.17),
        "ap-northeast-1" | "asia-northeast1" | "japaneast" => (35.68, 139.69),
        "ap-northeast-2" | "asia-northeast3" => (37.57, 126.98),
        "ap-south-1" | "asia-south1" => (19.08, 72.88),
        "sa-east-1" | "southamerica-east1" => (-23.55, -46.63),
        "af-south-1" => (-33.93, 18.42),
        _ => return None,
    })
}

fn cloud() -> Option<LocationFix> {
    let metadata = std::fs::read("/run/cloud-init/instance-data.json")
        .ok()
        .and_then(|v| serde_json::from_slice::<serde_json::Value>(&v).ok());
    let (latitude, longitude) = metadata
        .as_ref()
        .and_then(|v| region(v["v1"]["region"].as_str()?))
        .or_else(|| {
            [
                "AWS_REGION",
                "AWS_DEFAULT_REGION",
                "AZURE_REGION",
                "GOOGLE_CLOUD_REGION",
                "CLOUD_REGION",
            ]
            .iter()
            .find_map(|key| region(&std::env::var(key).ok()?))
        })?;
    Some(LocationFix {
        latitude,
        longitude,
        accuracy: 200_000.,
        source: LocationSource::Cloud,
    })
}

fn decode(bytes: &[u8]) -> Option<LocationFix> {
    let response: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let point = &response["location"];
    network_fix(
        point["latitude"].as_f64()?,
        point["longitude"].as_f64()?,
        point["city"].is_string(),
    )
}

fn network_fix(latitude: f64, longitude: f64, city: bool) -> Option<LocationFix> {
    let fix = LocationFix {
        latitude,
        longitude,
        accuracy: if city { 100_000. } else { 1_000_000. },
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
        assert_eq!(region("eu-west-1"), Some((53.35, -6.26)));
        assert_eq!(region("unknown"), None);
        assert!(decode(br#"{"location":{"latitude":100,"longitude":0}}"#).is_none());
        let fix = decode(br#"{"location":{"latitude":35,"longitude":50}}"#).unwrap();
        assert_eq!(fix.source.label(), "network");
        assert!(fix.accuracy >= 100_000.);
    }
}
