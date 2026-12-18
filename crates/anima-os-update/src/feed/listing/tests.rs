use super::{Feed, Listing};
use serde_json::{Value, json};

fn cases() -> Value {
    serde_json::from_str(include_str!("../../../tests/feed-2-cases.json")).unwrap()
}

fn listing(set: &Value) -> Listing {
    let mut payload = cases()["base"].clone();
    for (field, value) in set.as_object().unwrap() {
        payload[field] = value.clone();
    }
    serde_json::from_value(payload).unwrap()
}

fn entry(version: &str) -> Value {
    json!({
        "version": version,
        "system": "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-nixos-system-anima-Preview",
        "sha256": "b".repeat(64), "bytes": 1024, "unpackedBytes": 4096,
        "url": format!("https://releases.anima.ing/os/preview/x86_64-linux/{version}/system.nar.xz"),
    })
}

#[test]
fn the_updater_decides_each_shared_format_2_case_as_written() {
    let cases = cases();
    for case in cases["cases"].as_array().unwrap() {
        let mut payload = cases["base"].clone();
        for (field, value) in case["set"].as_object().into_iter().flatten() {
            payload[field] = value.clone();
        }
        for field in case["remove"].as_array().into_iter().flatten() {
            payload
                .as_object_mut()
                .unwrap()
                .remove(field.as_str().unwrap());
        }
        let feed = Feed::of_installed(case["feed"].as_str()).unwrap();
        let decided = serde_json::from_value::<Listing>(payload)
            .map_err(crate::Error::from)
            .and_then(|listing| listing.validate(&feed, case["now"].as_u64().unwrap()))
            .is_ok();
        assert_eq!(
            decided,
            case["accept"].as_bool().unwrap(),
            "{}",
            case["name"]
        );
    }
}

#[test]
fn a_device_takes_the_lowest_floor_above_its_version_else_the_target() {
    let listing = listing(&json!({"floors": [entry("20261101000000"), entry("20261111000000")]}));
    for (installed, chosen) in [
        (Some("20261001000000"), "20261101000000"),
        (Some("20261101000000"), "20261111000000"),
        (Some("20261105000000"), "20261111000000"),
        (Some("20261111000000"), "20261121000000"),
        (Some("20261121000000"), "20261121000000"),
        (None, "20261101000000"),
    ] {
        assert_eq!(listing.choose(installed).version, chosen, "{installed:?}");
    }
}

#[test]
fn a_chosen_release_carries_the_signed_lifetime_and_format_2() {
    let release = listing(&json!({})).choose(Some("20261001000000"));
    assert_eq!(release.format, 2);
    assert_eq!(release.issued_at, Some(1_795_000_000));
    assert_eq!(release.expires_at, Some(1_797_000_000));
    assert!(release.validate(&Feed::Legacy, 1_796_000_000).is_ok());
}

#[test]
fn only_a_listed_version_is_withdrawn() {
    let listing = listing(&json!({"withdrawn": ["20261120000000"]}));
    assert!(listing.withdrawn("20261120000000"));
    assert!(!listing.withdrawn("20261121000000"));
    assert!(!listing.withdrawn("2026112000000"));
}

proptest::proptest! {
    #[test]
    fn any_bytes_parse_and_validate_without_a_panic(bytes in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..4096)) {
        if let Ok(listing) = serde_json::from_slice::<Listing>(&bytes) {
            let _ = listing.validate(&Feed::Legacy, 1_796_000_000);
        }
    }

    #[test]
    fn a_chosen_release_is_never_below_the_installed_one_unless_it_is_the_target(
        floors in proptest::collection::btree_set(20_261_001u32..20_261_120, 0..8),
        installed in 20_261_001u32..20_261_200,
    ) {
        let floors: Vec<Value> = floors.iter().map(|day| entry(&format!("{day}000000"))).collect();
        let listing = listing(&json!({"floors": floors}));
        proptest::prop_assert!(listing.validate(&Feed::Legacy, 1_796_000_000).is_ok());
        let installed = format!("{installed}000000");
        let chosen = listing.choose(Some(&installed));
        proptest::prop_assert!(chosen.version > installed || chosen.version == "20261121000000");
    }
}
