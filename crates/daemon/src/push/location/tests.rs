use super::*;
use chrono::TimeDelta;
use daemon_core::wire::LocationFix;
#[test]
fn device_map_withdrawal_survives_restart_until_acknowledged() {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().join("private"));
    home.ensure().unwrap();
    let id = Uuid::from_u128(49);
    let now = Utc::now();
    let report = LocationReport {
        at: now - TimeDelta::hours(4),
        fix: None,
    };
    let bytes = serde_json::to_vec(&(id, report)).unwrap();
    private_file::write(home.dir(), "map-withdrawal", &bytes).unwrap();
    let mut first = Receiver::open(&home).unwrap();
    assert_eq!(first.latest(id, now), Some(report));
    drop(first);
    let mut second = Receiver::open(&home).unwrap();
    assert_eq!(second.latest(id, now), Some(report));
    second.acknowledge();
    assert!(second.latest(id, now).is_none());
    second.policy(id, false);
    assert!(home.dir().join("map-disabled").exists());
    second.policy(id, true);
    assert!(!home.dir().join("map-disabled").exists());
}

#[test]
fn device_map_prioritizes_measured_fixes() {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().join("private"));
    home.ensure().unwrap();
    let mut receiver = Receiver::open(&home).unwrap();
    let id = Uuid::from_u128(42);
    let now = Utc::now();
    let precise = LocationReport {
        at: now,
        fix: Some(LocationFix {
            latitude: 40.,
            longitude: 3.,
            accuracy: 12.,
            source: daemon_core::wire::LocationSource::System,
        }),
    };
    receiver.last = Some(precise);
    assert_eq!(receiver.latest(id, now), Some(precise));
    receiver.acknowledge();
    assert!(receiver.measured(now + TimeDelta::minutes(2)));
    assert!(!receiver.measured(now + TimeDelta::minutes(4)));
    let withdrawal = LocationReport { at: now, fix: None };
    receiver.last = Some(withdrawal);
    assert_eq!(receiver.latest(id, now), Some(withdrawal));
    assert_eq!(receiver.latest(id, now), Some(withdrawal));
    assert!(!receiver.measured(now));
}

#[test]
fn device_map_only_for_local_enrolment_and_until_expiry() {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().join("private"));
    home.ensure().unwrap();
    let mut receiver = Receiver::open(&home).unwrap();
    let socket = UnixDatagram::unbound().unwrap();
    let id = Uuid::from_u128(42);
    let now = Utc::now();
    let fix = LocationReport {
        at: now,
        fix: Some(LocationFix {
            source: daemon_core::wire::LocationSource::System,
            latitude: 20.0,
            longitude: 40.0,
            accuracy: 20.0,
        }),
    };
    let send = |device: Uuid, fix: LocationReport| {
        socket
            .send_to(
                &serde_json::to_vec(&(device, fix)).unwrap(),
                home.dir().join("map.sock"),
            )
            .unwrap();
    };
    send(Uuid::nil(), fix);
    assert_eq!(receiver.latest(id, now), None);
    send(id, fix);
    assert_eq!(receiver.latest(id, now), Some(fix));
    receiver.acknowledge();
    let withdrawal = LocationReport { at: now, fix: None };
    send(id, withdrawal);
    send(id, fix);
    assert_eq!(receiver.latest(id, now), Some(withdrawal));
    receiver.acknowledge();
    send(id, fix);
    assert_eq!(receiver.latest(id, now), None);
    let moved = LocationReport {
        at: now + TimeDelta::seconds(1),
        ..fix
    };
    send(id, moved);
    assert_eq!(receiver.latest(id, moved.at), Some(moved));
    assert_eq!(receiver.latest(id, moved.at + TimeDelta::minutes(5)), None);
}
