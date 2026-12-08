use super::Release;
use serde_json::Value;

fn decide(payload: Value, now: u64) -> bool {
    serde_json::from_value::<Release>(payload)
        .map_err(crate::Error::from)
        .and_then(|release| release.validate(now))
        .is_ok()
}

#[test]
fn the_updater_decides_each_shared_feed_case_as_written() {
    let cases: Value = serde_json::from_str(include_str!("../../tests/feed-cases.json")).unwrap();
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
        let now = case["now"].as_u64().unwrap();
        assert_eq!(
            decide(payload, now),
            case["accept"].as_bool().unwrap(),
            "{}",
            case["name"]
        );
    }
}

#[test]
fn a_release_without_a_lifetime_keeps_its_format_1_shape() {
    let cases: Value = serde_json::from_str(include_str!("../../tests/feed-cases.json")).unwrap();
    let release: Release = serde_json::from_value(cases["base"].clone()).unwrap();
    assert_eq!(serde_json::to_value(&release).unwrap(), cases["base"]);
}
