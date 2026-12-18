use super::{Feed, Release};
use serde_json::Value;

fn decide(payload: Value, feed: &Feed, now: u64) -> bool {
    serde_json::from_value::<Release>(payload)
        .map_err(crate::Error::from)
        .and_then(|release| release.validate(feed, now))
        .is_ok()
}

fn cases() -> Value {
    serde_json::from_str(include_str!("../../tests/feed-cases.json")).unwrap()
}

#[test]
fn the_updater_decides_each_shared_feed_case_as_written() {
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
        let now = case["now"].as_u64().unwrap();
        assert_eq!(
            decide(payload, &feed, now),
            case["accept"].as_bool().unwrap(),
            "{}",
            case["name"]
        );
    }
}

#[test]
fn a_release_without_a_lifetime_keeps_its_format_1_shape() {
    let cases = cases();
    let release: Release = serde_json::from_value(cases["base"].clone()).unwrap();
    assert_eq!(serde_json::to_value(&release).unwrap(), cases["base"]);
}

#[test]
fn a_device_without_a_profiles_file_reads_the_feed_that_it_always_read() {
    let feed = Feed::of_installed(None).unwrap();
    assert_eq!(feed, Feed::Legacy);
    assert_eq!(
        feed.listing(),
        "https://releases.anima.ing/os/preview/x86_64-linux/feed-2.json"
    );
}

#[test]
fn a_device_with_a_profiles_file_reads_the_feed_of_its_set() {
    for (installed, latest) in [
        ("base\n", "sets/base/feed-2.json"),
        ("intel\n", "sets/intel/feed-2.json"),
        ("amd-intel-nvidia\n", "sets/amd-intel-nvidia/feed-2.json"),
    ] {
        let feed = Feed::of_installed(Some(installed)).unwrap();
        assert_eq!(
            feed.listing(),
            format!("https://releases.anima.ing/os/preview/x86_64-linux/{latest}")
        );
    }
}

#[test]
fn a_profiles_file_that_names_no_set_stops_the_update_and_never_falls_back() {
    for installed in [
        "",
        "\n",
        "nvidia-amd",
        "../base",
        "amd/../../x",
        "AMD",
        "amd amd",
    ] {
        assert!(
            Feed::of_installed(Some(installed)).is_err(),
            "{installed:?}"
        );
    }
}
