use std::cmp::Ordering;

use crate::proposals::tag::Scheme;

fn scheme(version: &str) -> Scheme {
    Scheme::read(version).expect("a version")
}

#[test]
fn h318_versions_are_in_one_scheme_when_only_their_numbers_differ() {
    let same = |left, right| scheme(left).same_as(&scheme(right));
    assert!(same("1.2.3", "1.10.0"));
    assert!(same("7.0.3.10918-ls328", "7.0.4.11002-ls330"));
    assert!(same("5.3.0_v2.1.2-ls487", "5.4.1_v2.1.3-ls490"));
    assert!(
        same("2026.12.19-d32e8c0b9", "2026.12.20-0a1b2c3d4"),
        "a commit name is not compared"
    );
    assert!(!same("1.2.3", "1.3.0-rc1"));
    assert!(!same("1.2.3", "1.3"), "a tag of a minor version moves");
    assert!(!same("1.2.3", "v1.3.0"));
    assert!(!same(
        "v2.4.1.0_stable_2026-10-29-ls318",
        "v2.4.2.0_beta_2026-11-02-ls319"
    ));
}

#[test]
fn h318_a_pre_release_or_a_tag_with_no_number_is_not_stable() {
    for version in [
        "2.0.0-beta.28",
        "1.3.0-rc1",
        "0.9.7-rc0",
        "1.0.0-alpha",
        "4.1.0-nightly",
    ] {
        assert!(scheme(version).pre_release(), "{version}");
    }
    for version in [
        "1.2.3",
        "0.18.4-tensorrt",
        "158.0.8127.88-r2",
        "12.4ubu2604-ls59",
    ] {
        assert!(!scheme(version).pre_release(), "{version}");
    }
    assert!(scheme("latest").moves() && scheme("stable").moves());
    assert!(!scheme("1").moves());
}

#[test]
fn h318_numbers_order_versions_and_the_first_number_that_is_not_0_is_the_major() {
    assert_eq!(
        scheme("0.40.100").order(&scheme("0.40.99")),
        Ordering::Greater
    );
    assert_eq!(scheme("1.10.0").order(&scheme("1.9.9")), Ordering::Greater);
    assert_eq!(
        scheme("7.0.3.10918-ls331").order(&scheme("7.0.3.10918-ls328")),
        Ordering::Greater
    );
    assert_eq!(scheme("4.0.0").major(), [4]);
    assert_eq!(scheme("0.40.25").major(), [0, 40]);
    assert_eq!(scheme("0.0.3").major(), [0, 0, 3]);
    assert_eq!(scheme("2026.12.16").major(), [2026]);
    assert!(
        Scheme::read("1.99999999999999999999").is_none(),
        "a number past 64 bits"
    );
}
