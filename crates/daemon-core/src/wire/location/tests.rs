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
