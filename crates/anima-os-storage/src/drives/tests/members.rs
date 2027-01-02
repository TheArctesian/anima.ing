//! Which drives belong to the system, which are missing, and when two copies are claimed.
use super::*;

#[test]
fn a_recorded_drive_that_is_gone_is_listed_as_missing_under_the_same_name() {
    let disks = [disk("/dev/sdb", "DATA-1", DATA)];
    let volumes = [Volume {
        uuid: DATA.parse().expect("a UUID"),
        model: Some("Model".into()),
        serial: Some("DATA-1".into()),
    }];
    let mounted = [Filesystem {
        uuid: DATA.into(),
        role: Role::Data,
        members: Some(BTreeMap::from([(
            "/dev/sdb2".to_owned(),
            Errors::default(),
        )])),
    }];
    let here = Place {
        volumes: &volumes,
        ..place(&disks, &mounted, None)
    };
    let connected = read(&disks[0], good(), &here, None);
    assert_eq!(connected.drives.len(), 1);
    let without = Place { disks: &[], ..here };
    let gone = compose::reading(Vec::new(), &without, None, now());
    assert_eq!(gone.drives.len(), 1);
    assert_eq!(
        (gone.drives[0].role, gone.drives[0].health),
        (Role::Missing, Health::Missing)
    );
    assert_eq!(gone.drives[0].id, connected.drives[0].id);
    assert!(!gone.drives[0].of_system);
}

#[test]
fn protection_is_claimed_only_for_two_present_drives_with_two_copies_of_everything() {
    let disks = [disk("/dev/sda", "1", SYSTEM), disk("/dev/sdb", "2", SYSTEM)];
    let clean = Errors::default();
    let two = [("/dev/sda2", clean), ("/dev/sdb2", clean)];
    let space = |mirrored, missing| {
        Some(Space {
            missing,
            mirrored,
            ..ALONE
        })
    };
    for (members, space, state, can_lose) in [
        (two.as_slice(), space(true, false), Cover::Protected, 1),
        (two.as_slice(), space(false, false), Cover::Converting, 0),
        (two.as_slice(), space(true, true), Cover::Degraded, 0),
        (
            [("/dev/sda2", clean), ("devid:2", clean)].as_slice(),
            space(true, false),
            Cover::Degraded,
            0,
        ),
    ] {
        let mounted = [system(members)];
        let reading = read(&disks[0], good(), &place(&disks, &mounted, space), None);
        assert_eq!(
            (reading.protection.state, reading.protection.can_lose),
            (state, can_lose)
        );
        let absent = members.iter().any(|(path, _)| path.starts_with("devid:"));
        assert_eq!(reading.drives.len(), if absent { 2 } else { 1 });
    }
}

#[test]
fn a_server_that_cannot_write_says_so_and_is_not_protected() {
    let disks = [disk("/dev/sda", "1", SYSTEM), disk("/dev/sdb", "2", SYSTEM)];
    let clean = Errors::default();
    let mounted = [system(&[("/dev/sda2", clean), ("/dev/sdb2", clean)])];
    let space = Space {
        mirrored: true,
        ..ALONE
    };
    let whole = place(&disks, &mounted, Some(space));
    let works = read(&disks[0], good(), &whole, None).when(false);
    assert_eq!(works.protection.can_lose, 1);
    let text = serde_json::to_value(&works).expect("JSON");
    assert!(text.get("readOnly").is_none());

    let text = serde_json::to_value(works.when(true)).expect("JSON");
    assert_eq!(text["readOnly"], true);
    assert_eq!(text["protection"]["state"], "degraded");
    assert_eq!(text["protection"]["canLose"], 0);
}

#[test]
fn a_member_that_went_away_while_mounted_is_missing_though_its_path_stays() {
    let clean = Errors::default();
    let mounted = [system(&[("/dev/sda2", clean), ("/dev/sdb2", clean)])];
    let space = Space {
        mirrored: true,
        ..ALONE
    };
    let alone = vec![disk("/dev/sda", "1", SYSTEM)];
    let replaced = vec![disk("/dev/sda", "1", SYSTEM), disk("/dev/sdb", "9", "")];
    for disks in [alone, replaced] {
        let place = place(&disks, &mounted, Some(space.clone()));
        let reading = read(&disks[0], good(), &place, None);
        assert_eq!(reading.protection.state, Cover::Degraded);
        assert_eq!(reading.protection.can_lose, 0);
        let last = reading.drives.last().expect("a drive");
        assert_eq!((last.role, last.health), (Role::Missing, Health::Missing));
        assert!(last.of_system);
    }
}

#[test]
fn an_old_copy_that_came_back_is_unused_and_its_member_is_missing_by_name() {
    let clean = Errors::default();
    let disks = [disk("/dev/sda", "1", SYSTEM), disk("/dev/sdb", "2", SYSTEM)];
    let mounted = [system(&[("/dev/sda2", clean), ("/dev/sdb2", clean)])];
    let recorded = ["1", "2"].map(|serial| Recorded {
        devid: 1,
        model: Some("Model".into()),
        serial: Some(serial.into()),
        bytes: 1000,
    });
    let space = Space {
        mirrored: true,
        ..ALONE
    };
    for (work, in_use) in [
        (Work::None, Vec::new()),
        (
            Work::Failed(record::Kind::Protect),
            vec!["/dev/sda2".to_owned()],
        ),
        (
            Work::Failed(record::Kind::Replace),
            vec!["/dev/sda2".to_owned()],
        ),
    ] {
        let alone = Place {
            standing: Standing {
                work,
                ..standing(Start::Alone("1".into()))
            },
            in_use,
            recorded: recorded.to_vec(),
            ..place(&disks, &mounted, Some(space.clone()))
        };
        returned(&alone);
    }
}

fn returned(alone: &Place) {
    let reading = compose::reading(
        alone.disks.iter().map(|disk| (disk, good())).collect(),
        alone,
        None,
        now(),
    );
    let roles: Vec<_> = reading
        .drives
        .iter()
        .map(|drive| (drive.role, drive.serial.as_deref()))
        .collect();
    assert_eq!(
        roles,
        [
            (Role::System, Some("1")),
            (Role::Unused, Some("2")),
            (Role::Missing, Some("2"))
        ]
    );
    assert_eq!(reading.protection.state, Cover::Degraded);
}
