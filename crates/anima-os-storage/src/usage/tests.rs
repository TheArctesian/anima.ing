use super::{Docker, Gap, Kind, Share, divide};
use crate::btrfs::{Space, Subvolume};

const SPACE: Space = Space {
    total: 1000,
    free: 400,
    missing: false,
    mirrored: false,
};

fn rows() -> Vec<Subvolume> {
    [
        ("@nix", 100, 100),
        ("@var", 200, 200),
        ("@persist", 50, 50),
        ("@persist/anima-workspaces/one", 90, 30),
        ("@persist/else", 10, 10),
    ]
    .map(|(path, referenced, exclusive)| Subvolume {
        path: path.into(),
        referenced,
        exclusive,
    })
    .into()
}

fn bytes(kinds: &[Share], kind: Kind) -> Option<u64> {
    kinds
        .iter()
        .find(|share| share.kind == kind)
        .map(|share| share.bytes)
}

#[test]
fn the_kinds_always_add_up_to_the_used_space() {
    let (kinds, gaps) = divide(&SPACE, Ok(&rows()), Ok(Docker { apps: 80, data: 60 }));
    assert_eq!(bytes(&kinds, Kind::System), Some(100));
    assert_eq!(bytes(&kinds, Kind::Workspaces), Some(30));
    assert_eq!(
        (bytes(&kinds, Kind::Apps), bytes(&kinds, Kind::AppData)),
        (Some(80), Some(60))
    );
    assert_eq!(kinds.iter().map(|share| share.bytes).sum::<u64>(), 600);
    assert_eq!(gaps, []);
}

#[test]
fn an_estimate_never_exceeds_the_place_that_holds_it() {
    for (docker, apps, data) in [
        (
            Docker {
                apps: 900,
                data: 150,
            },
            50,
            150,
        ),
        (Docker { apps: 1, data: 900 }, 0, 200),
    ] {
        let (kinds, _) = divide(&SPACE, Ok(&rows()), Ok(docker));
        assert_eq!(
            (bytes(&kinds, Kind::Apps), bytes(&kinds, Kind::AppData)),
            (Some(apps), Some(data))
        );
    }
}

#[test]
fn what_was_not_measured_is_named_and_never_shown_as_zero() {
    let (kinds, gaps) = divide(
        &SPACE,
        Err("limits-unreadable"),
        Ok(Docker { apps: 80, data: 60 }),
    );
    assert_eq!(
        kinds,
        [Share {
            kind: Kind::Other,
            bytes: 600,
            estimated: false
        }]
    );
    assert_eq!(gaps.len(), 4);
    let (kinds, gaps) = divide(&SPACE, Ok(&rows()), Err("docker-unavailable"));
    assert_eq!(bytes(&kinds, Kind::Apps), None);
    assert_eq!(
        gaps[1],
        Gap {
            kind: Kind::AppData,
            reason: "docker-unavailable".into()
        }
    );
}
