//! D18-ATLAS-RESOLVE. Resolve one device at a supplied instant, without retaining history.
use super::{LocationFix, LocationReport, LocationSource};
use chrono::{DateTime, TimeDelta, Utc};
use std::cmp::Ordering;

pub const RETENTION: TimeDelta = TimeDelta::days(7);

/// The caller establishes trust and consent before supplying candidates.
/// Reports are observations from this device. A withdrawal supersedes all earlier
/// device reports, including simultaneous fixes. Site membership and pins persist.
#[derive(Default)]
pub struct Evidence<'a> {
    pub pin: Option<LocationFix>,
    pub reports: &'a [LocationReport],
    pub inherited: Option<LocationReport>,
    pub verified_site: Option<LocationFix>,
    /// Prior measurement for movement detection only. Never a placement candidate.
    pub previous: Option<LocationReport>,
}

/// Declaration order gives the priority among current candidates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Provenance {
    Pin,
    Gps,
    System,
    Cloud,
    Inherited,
    VerifiedSite,
    Network,
}

impl Provenance {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pin => "pin",
            Self::Gps => "gps",
            Self::System => "system",
            Self::Cloud => "cloud",
            Self::Inherited => "inherited",
            Self::VerifiedSite => "verified_site",
            Self::Network => "network",
        }
    }

    fn measured(self) -> bool {
        matches!(self, Self::Gps | Self::System)
    }
}

impl From<LocationSource> for Provenance {
    fn from(source: LocationSource) -> Self {
        match source {
            LocationSource::Gps => Self::Gps,
            LocationSource::System => Self::System,
            LocationSource::Cloud => Self::Cloud,
            LocationSource::Network => Self::Network,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Position {
    /// Use provenance for display. The fix preserves the original sensor and
    /// its horizontal uncertainty radius in metres, including for inherited fixes.
    pub fix: LocationFix,
    pub provenance: Provenance,
    pub observed_at: Option<DateTime<Utc>>,
    pub stale: bool,
}

impl Position {
    #[must_use]
    pub const fn confidence(self) -> &'static str {
        if self.stale {
            return "low";
        }
        match self.provenance {
            Provenance::Pin => "high",
            Provenance::Gps | Provenance::System if self.fix.accuracy > 500.0 => "low",
            Provenance::Gps | Provenance::System if self.fix.accuracy > 100.0 => "medium",
            Provenance::Gps | Provenance::System => "high",
            Provenance::Cloud | Provenance::Inherited | Provenance::VerifiedSite => "medium",
            Provenance::Network => "low",
        }
    }

    fn preference(&self, other: &Self) -> Ordering {
        // Last known means the most recent retained fix, whatever its source.
        if self.stale && other.stale && self.observed_at != other.observed_at {
            return other.observed_at.cmp(&self.observed_at);
        }
        (self.stale, self.provenance)
            .cmp(&(other.stale, other.provenance))
            .then_with(|| other.observed_at.cmp(&self.observed_at))
            .then_with(|| self.fix.accuracy.total_cmp(&other.fix.accuracy))
            .then_with(|| self.fix.latitude.total_cmp(&other.fix.latitude))
            .then_with(|| self.fix.longitude.total_cmp(&other.fix.longitude))
    }

    fn disjoint(self, other: Self) -> bool {
        let a = self.fix;
        let b = other.fix;
        let half_chord = ((a.latitude - b.latitude).to_radians() / 2.0).sin().powi(2)
            + a.latitude.to_radians().cos()
                * b.latitude.to_radians().cos()
                * ((a.longitude - b.longitude).to_radians() / 2.0)
                    .sin()
                    .powi(2);
        let metres = 12_742_000.0 * half_chord.sqrt().min(1.0).asin();
        metres > a.accuracy + b.accuracy
    }
}

pub struct Resolution {
    pub selected: Option<Position>,
    pub automatic: Option<Position>,
    /// Current evidence disagrees with the selected position outside both radii.
    pub conflict: bool,
    /// A fresh automatic measurement moved beyond the previous measurement's uncertainty.
    pub moved: bool,
}

fn fixed(fix: LocationFix, provenance: Provenance, now: DateTime<Utc>) -> Option<Position> {
    let report = LocationReport {
        at: now,
        fix: Some(fix),
    };
    report.valid(now).then_some(Position {
        fix,
        provenance,
        observed_at: None,
        stale: false,
    })
}

fn observation(report: LocationReport, now: DateTime<Utc>) -> Option<Position> {
    let fix = report.fix?;
    if now - report.at >= RETENTION || !report.valid(now.min(report.at)) {
        return None;
    }
    Some(Position {
        fix,
        provenance: fix.source.into(),
        observed_at: Some(report.at),
        stale: !report.valid(now),
    })
}

#[must_use]
pub fn resolve(now: DateTime<Utc>, evidence: &Evidence<'_>) -> Resolution {
    let withdrawal = evidence
        .reports
        .iter()
        .filter(|r| r.fix.is_none() && r.valid(now.min(r.at)))
        .map(|r| r.at)
        .max();
    let current = |r: LocationReport| {
        if withdrawal.is_some_and(|at| r.at <= at) {
            return None;
        }
        observation(r, now)
    };
    let inherited = evidence
        .inherited
        .and_then(|r| observation(r, now))
        .map(|p| Position {
            provenance: Provenance::Inherited,
            ..p
        });
    let site = evidence
        .verified_site
        .and_then(|f| fixed(f, Provenance::VerifiedSite, now));
    let candidates = evidence
        .reports
        .iter()
        .copied()
        .filter_map(current)
        .chain(inherited)
        .chain(site);
    let automatic = candidates.clone().min_by(Position::preference);
    let selected = evidence
        .pin
        .and_then(|f| fixed(f, Provenance::Pin, now))
        .or(automatic);
    let conflict = selected.is_some_and(|p| {
        !p.stale
            && candidates
                .filter(|q| !q.stale && q.provenance != p.provenance)
                .any(|q| p.disjoint(q))
    });
    let moved = automatic
        .zip(evidence.previous.and_then(current))
        .is_some_and(movement);
    Resolution {
        selected,
        automatic,
        conflict,
        moved,
    }
}

fn movement((p, prev): (Position, Position)) -> bool {
    !p.stale
        && p.provenance.measured()
        && prev.provenance.measured()
        && p.observed_at > prev.observed_at
        && p.disjoint(prev)
}

#[cfg(test)]
mod tests {
    use super::*;
    use LocationSource::{Cloud, Gps, Network, System};

    const NOW: DateTime<Utc> = DateTime::UNIX_EPOCH;

    fn evidence(reports: &[LocationReport]) -> Evidence<'_> {
        Evidence {
            reports,
            ..Evidence::default()
        }
    }

    fn report(source: LocationSource, longitude: f64, minutes: i64) -> LocationReport {
        LocationReport {
            at: NOW - TimeDelta::minutes(minutes),
            fix: Some(LocationFix {
                source,
                latitude: 0.0,
                longitude,
                accuracy: 100.0,
            }),
        }
    }

    #[test]
    fn coarse_native_readings_do_not_claim_high_confidence() {
        let mut reading = report(System, 1.0, 0);
        for (radius, expected) in [(20.0, "high"), (250.0, "medium"), (3000.0, "low")] {
            reading.fix.as_mut().unwrap().accuracy = radius;
            let resolved = resolve(NOW, &evidence(&[reading]));
            assert_eq!(resolved.automatic.unwrap().confidence(), expected);
        }
    }

    #[test]
    fn pin_preserves_automatic_preview_and_current_source_order() {
        let reports = [
            report(Network, 1.0, 0),
            report(Cloud, 2.0, 0),
            report(System, 3.0, 0),
            report(Gps, 4.0, 4),
        ];
        let mut e = Evidence {
            pin: report(System, 5.0, 0).fix,
            inherited: Some(report(Gps, 6.0, 1)),
            verified_site: report(System, 7.0, 0).fix,
            ..Evidence::default()
        };
        for (count, expected) in [
            (4, Provenance::Gps),
            (3, Provenance::System),
            (2, Provenance::Cloud),
            (1, Provenance::Inherited),
        ] {
            e.reports = &reports[..count];
            let result = resolve(NOW, &e);
            assert_eq!(result.selected.unwrap().provenance, Provenance::Pin);
            assert_eq!(result.automatic.unwrap().provenance, expected);
            assert!(result.conflict);
        }
        e.pin = None;
        e.inherited = None;
        let site = resolve(NOW, &e).selected.unwrap();
        assert_eq!(site.provenance.label(), "verified_site");
        e.verified_site = None;
        assert_eq!(resolve(NOW, &e).selected.unwrap().confidence(), "low");
    }

    #[test]
    fn last_known_uses_latest_fix_only_until_expiry() {
        let reports = [
            report(Gps, 1.0, 6),
            report(System, 2.0, 5),
            report(Network, 3.0, 0),
        ];
        let mut e = evidence(&reports);
        let fresh = resolve(NOW, &e).selected.unwrap();
        assert_eq!(fresh.provenance, Provenance::Network);
        e.reports = &reports[..2];
        let last = resolve(NOW, &e).selected.unwrap();
        assert!(last.stale);
        assert_eq!(last.provenance, Provenance::System);
        assert_eq!(last.confidence(), "low");
        let expiry = reports[1].at + RETENTION;
        let before = expiry - TimeDelta::seconds(1);
        assert!(resolve(before, &e).selected.is_some());
        assert!(resolve(expiry, &e).selected.is_none());
    }

    #[test]
    fn withdrawal_blocks_replay_and_future_or_invalid_fixes() {
        let withdrawal = LocationReport { at: NOW, fix: None };
        let reports = [
            withdrawal,
            report(Gps, 0.0, 0),
            report(System, 1.0, 6),
            report(Gps, 0.0, -2),
            report(System, f64::NAN, -1),
        ];
        let e = evidence(&reports);
        assert!(resolve(NOW, &e).selected.is_none());
    }

    #[test]
    fn movement_and_conflict_account_for_uncertainty_across_date_line() {
        let prior = report(System, -179.9995, 2);
        for (longitude, changed) in [(179.9995, false), (179.99, true)] {
            let reports = [report(Gps, longitude, 0), prior];
            let e = Evidence {
                previous: Some(prior),
                ..evidence(&reports)
            };
            let result = resolve(NOW, &e);
            assert_eq!(result.moved, changed);
            assert_eq!(result.conflict, changed);
        }
    }

    #[test]
    fn ties_resolve_independently_of_input_order() {
        let a = report(Gps, 0.0, 0);
        let b = report(Gps, 1.0, 0);
        for reports in [[a, b], [b, a]] {
            let e = evidence(&reports);
            assert!(Some(resolve(NOW, &e).selected.unwrap().fix) == a.fix);
        }
    }
}
