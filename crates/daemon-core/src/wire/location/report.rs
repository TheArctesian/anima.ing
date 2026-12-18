//! A device's latest observation. No history or separate device identifier.
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LocationSource {
    #[default]
    System,
    Gps,
    Cloud,
    Network,
}

impl LocationSource {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Gps => "gps",
            Self::Cloud => "cloud",
            Self::Network => "network",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LocationFix {
    #[serde(default)]
    pub source: LocationSource,
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy: f64,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LocationReport {
    pub at: DateTime<Utc>,
    // Only an explicit null withdraws. A missing field is malformed.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub fix: Option<LocationFix>,
}

impl std::fmt::Debug for LocationReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LocationReport([redacted])")
    }
}

impl LocationReport {
    #[must_use]
    pub fn valid(&self, now: DateTime<Utc>) -> bool {
        now - self.at
            < if self.fix.is_none() {
                super::resolution::RETENTION
            } else {
                TimeDelta::minutes(5)
            }
            && self.at - now <= TimeDelta::minutes(1)
            && self.fix.is_none_or(|fix| {
                fix.latitude.abs() <= 85.0
                    && fix.longitude.abs() <= 180.0
                    && fix.accuracy.is_finite()
                    && fix.accuracy >= 0.0
            })
    }
}
