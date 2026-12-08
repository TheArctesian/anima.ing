use super::{Known, admit};

const RUNNING: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-nixos-system-anima-A";
const STAGED: &str = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-nixos-system-anima-B";
const OTHER: &str = "/nix/store/cccccccccccccccccccccccccccccccc-nixos-system-anima-C";

#[test]
fn a_fresh_node_refuses_a_release_older_than_the_system_it_runs() {
    let installed = [Known {
        version: "20261201000000",
        system: Some(RUNNING),
    }];
    assert!(admit("20261130235959", OTHER, &installed).is_err());
    assert!(admit("20261201000001", OTHER, &installed).is_ok());
}

#[test]
fn the_floor_is_the_higher_of_the_installed_and_the_highest_staged_version() {
    let known = [
        Known {
            version: "20261201000000",
            system: Some(RUNNING),
        },
        Known {
            version: "20261205000000",
            system: Some(STAGED),
        },
    ];
    assert!(admit("20261203000000", OTHER, &known).is_err());
    assert!(admit("20261206000000", OTHER, &known).is_ok());
    let staged_first = [
        Known {
            version: "20261205000000",
            system: None,
        },
        Known {
            version: "20261201000000",
            system: Some(RUNNING),
        },
    ];
    assert!(admit("20261203000000", OTHER, &staged_first).is_err());
}

#[test]
fn the_same_version_is_accepted_only_with_the_same_system() {
    let known = [Known {
        version: "20261205000000",
        system: Some(STAGED),
    }];
    assert!(admit("20261205000000", STAGED, &known).is_ok());
    assert!(admit("20261205000000", OTHER, &known).is_err());
    let unknown_system = [Known {
        version: "20261205000000",
        system: None,
    }];
    assert!(admit("20261205000000", OTHER, &unknown_system).is_ok());
}

#[test]
fn a_node_that_knows_no_release_accepts_any_valid_version() {
    assert!(admit("19700101000000", OTHER, &[]).is_ok());
}
