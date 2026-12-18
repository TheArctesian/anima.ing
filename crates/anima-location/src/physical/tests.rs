use super::*;
use daemon_core::wire::{LocationFix, LocationSource};
use uuid::Uuid;

#[test]
fn gateway_tokens_are_canonical_scoped_and_change_with_hardware() {
    let token = digest([1; 32], "10:20:3:4:5:ab").unwrap();
    assert_eq!(Some(token), digest([1; 32], "10-20-03-04-05-AB"));
    assert_ne!(Some(token), digest([2; 32], "10:20:03:04:05:ab"));
    assert_ne!(Some(token), digest([1; 32], "10:20:03:04:05:ac"));
    for address in [
        "(incomplete)",
        "00:00:00:00:00:00",
        "01:00:00:00:00:01",
        "02:00:00:00:00:01",
        "00:50:56:01:02:03",
        "00:00:5e:00:01:01",
        "10:20:30:40:50",
        "10:20:30:40:50:60:70",
    ] {
        assert!(digest([1; 32], address).is_none());
    }
}

fn donor(id: u128, longitude: f64) -> Donor {
    Donor {
        device: Uuid::from_u128(id),
        fix: LocationFix {
            source: LocationSource::Gps,
            latitude: 0.,
            longitude,
            accuracy: 15.,
        },
    }
}

#[test]
fn independent_measurements_cover_uncertainty_across_the_date_line() {
    let east = donor(1, 179.999);
    let mut west = donor(2, -179.999);
    west.fix.source = LocationSource::System;
    west.fix.accuracy = 40.;
    let position = consensus(&[east, west], None).unwrap();
    assert!((512.0..513.0).contains(&position.accuracy));
    assert!(consensus(&[west, east], None) == Some(position));
    assert!(consensus(&[east, west, donor(3, 175.)], None).is_none());
}

#[test]
fn verified_site_corroborates_but_cannot_supply_a_measurement() {
    let first = donor(1, 10.);
    let site = Position {
        latitude: 0.,
        longitude: 10.,
        accuracy: 100.,
    };
    assert!(consensus(&[], Some(site)).is_none());
    assert!(consensus(&[first], None).is_none());
    assert!(consensus(&[first, first], None).is_none());
    assert!(consensus(&[first], Some(site)).is_some());
    assert!(consensus(&[donor(1, 11.), donor(2, 11.)], Some(site)).is_none());
    for source in [LocationSource::Cloud, LocationSource::Network] {
        let mut indirect = first;
        indirect.fix.source = source;
        assert!(consensus(&[indirect], Some(site)).is_none());
    }
    for error in [f64::NAN, 0., -1., 501.] {
        let mut coarse = first;
        coarse.fix.accuracy = error;
        assert!(consensus(&[coarse], Some(site)).is_none());
        assert!(
            consensus(
                &[first],
                Some(Position {
                    accuracy: error,
                    ..site
                })
            )
            .is_none()
        );
    }
}
