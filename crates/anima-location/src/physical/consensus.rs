use daemon_core::wire::{LocationFix, LocationSource};
use uuid::Uuid;

/// One fresh, trusted, consented observation from another device on this token.
/// The hub must authenticate the device and exclude the recipient before calling.
#[derive(Clone, Copy)]
pub struct Donor {
    pub device: Uuid,
    pub fix: LocationFix,
}

/// Degrees and horizontal uncertainty in metres. Never feed an inferred position
/// back as a measured fix or use it to verify a site.
#[derive(Clone, Copy, PartialEq)]
pub struct Position {
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy: f64,
}

// A LAN may span multiple buildings. Reject coarse evidence, allow a short
// separation between observers, and never advertise GPS precision for a LAN.
const MAX_ERROR: f64 = 500.;
const LAN_RADIUS: f64 = 250.;

impl Position {
    fn plausible(self) -> bool {
        self.latitude.abs() <= 85.
            && self.longitude.abs() <= 180.
            && self.accuracy > 0.
            && self.accuracy <= MAX_ERROR
    }

    fn distance(self, other: Self) -> f64 {
        let lat = ((other.latitude - self.latitude).to_radians() / 2.).sin();
        let lon = ((other.longitude - self.longitude).to_radians() / 2.).sin();
        let a = lat * lat
            + lon * lon * self.latitude.to_radians().cos() * other.latitude.to_radians().cos();
        12_742_000. * a.sqrt().min(1.).asin()
    }

    fn agrees(self, other: Self) -> bool {
        self.distance(other) <= (self.accuracy + other.accuracy + LAN_RADIUS).min(500.)
    }
}

/// Require distinct direct measurements, or one and an independently verified
/// physical site. Any duplicate, indirect source or conflicting point vetoes
/// inheritance. Anchor on the most accurate measurement (stable tie by device)
/// and cover every observer's error circle plus the possible LAN extent.
#[must_use]
pub fn consensus(donors: &[Donor], verified_site: Option<Position>) -> Option<Position> {
    if donors.len() < 2 && verified_site.is_none() {
        return None;
    }
    let mut points = std::collections::BTreeMap::new();
    for donor in donors {
        let LocationFix {
            source,
            latitude,
            longitude,
            accuracy,
        } = donor.fix;
        let point = Position {
            latitude,
            longitude,
            accuracy,
        };
        if !matches!(source, LocationSource::Gps | LocationSource::System)
            || donor.device.is_nil()
            || !point.plausible()
            || points.insert(donor.device, point).is_some()
        {
            return None;
        }
    }
    let anchor = *points
        .values()
        .min_by(|a, b| a.accuracy.total_cmp(&b.accuracy))?;
    let mut radius: f64 = 0.;
    for point in points.values().copied().chain(verified_site) {
        if !point.plausible() || !points.values().all(|other| point.agrees(*other)) {
            return None;
        }
        radius = radius.max(anchor.distance(point) + point.accuracy);
    }
    Some(Position {
        accuracy: radius + LAN_RADIUS,
        ..anchor
    })
}
