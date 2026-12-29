//! The client parses this answer, so its sample decides the members and their types.
use super::{super::backups, *};
use serde_json::Value;
use std::path::Path;

/// `None` only in the Nix build of the session, which copies the crates and not the client.
fn sample() -> Option<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../apps/client/src/lib/server-home/console/home.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        assert!(!path.ancestors().nth(6).is_some_and(Path::exists));
        return None;
    };
    Some(serde_json::from_str(&text).expect("sample"))
}

/// Each member of the two values with its type, in both directions.
fn same_shape(at: &str, ours: &Value, theirs: &Value) {
    match (ours, theirs) {
        (Value::Object(ours), Value::Object(theirs)) => {
            let names = |map: &serde_json::Map<_, _>| {
                let mut names: Vec<String> = map.keys().cloned().collect();
                names.sort();
                names
            };
            assert_eq!(names(ours), names(theirs), "the members of {at}");
            for (name, own) in ours {
                same_shape(&format!("{at}.{name}"), own, &theirs[name]);
            }
        }
        (Value::Array(ours), Value::Array(theirs)) => {
            if let Some((own, their)) = ours.first().zip(theirs.first()) {
                same_shape(&format!("{at}[]"), own, their);
            }
        }
        // The client accepts null for each value that a machine may not know.
        (Value::Null, _) | (_, Value::Null) => {}
        _ => assert_eq!(
            std::mem::discriminant(ours),
            std::mem::discriminant(theirs),
            "the type of {at}"
        ),
    }
}

#[test]
fn a_composed_home_has_the_members_and_types_of_the_client_sample() {
    let Some(sample) = sample() else { return };
    let mut parts = healthy();
    if let Part::Known { value, .. } = &mut parts.drives {
        value.disks[0].health = DiskHealth::Watch;
    }
    parts.backups = part(backups::Copies {
        state: backups::State::Ok,
        copied_at: Some(AT),
        next_at: Some(AT),
        not_covered: Some(2),
    });
    let home = serde_json::to_value(home(parts)).expect("home");
    same_shape("home", &home, &sample);
}

#[test]
fn the_client_sample_survives_these_types_without_a_change() {
    let Some(sample) = sample() else { return };
    let home: Home = serde_json::from_value(sample.clone()).expect("every word of the sample");
    assert_eq!(
        numbers(serde_json::to_value(home).expect("home")),
        numbers(sample)
    );
}

/// JSON of the client does not tell 41 from 41.0.
fn numbers(value: Value) -> Value {
    match value {
        Value::Number(number) => Value::from(number.as_f64()),
        Value::Array(values) => values.into_iter().map(numbers).collect(),
        Value::Object(members) => members
            .into_iter()
            .map(|(name, value)| (name, numbers(value)))
            .collect(),
        other => other,
    }
}

#[test]
fn these_rules_give_the_health_and_the_needs_of_the_client_sample() {
    let Some(sample) = sample() else { return };
    let given: Home = serde_json::from_value(sample.clone()).expect("sample");
    let ours = serde_json::to_value(home(given.parts)).expect("home");
    for name in ["health", "needsYou"] {
        assert_eq!(ours[name]["value"], sample[name]["value"], "{name}");
    }
}
