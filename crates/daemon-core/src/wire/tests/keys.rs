use std::fmt::{Debug, Display};

use proptest::prelude::*;
use static_assertions::assert_not_impl_any;
use zeroize::Zeroizing;

use super::{assert_malformed, checked};
use crate::wire::{
    Batch, BatchKeepAwake, BatchKeys, FetchedKey, KeepAwakeMode, KeepAwakeState, KeyValue,
    KeyVersion, MAX_KEYS, PushAccepted, ScreenSharingAsk, VncOutcome, VncPassword, VncReport,
    is_key_name,
};

assert_not_impl_any!(KeyValue: Debug, Display, Clone, PartialEq);
assert_not_impl_any!(FetchedKey: Debug, Display, Clone);
assert_not_impl_any!(VncPassword: Debug, Display, Clone);

fn held(name: &str, version: u32) -> KeyVersion {
    KeyVersion {
        name: name.to_owned(),
        version,
    }
}

#[test]
fn r_147_a_batch_hands_over_the_versions_its_cache_holds() {
    let list = vec![held("cloudflare.dns", 3), held("ollama.token", 1)];
    let accepted = checked(|batch| batch.keys = Some(BatchKeys { held: list.clone() })).unwrap();
    assert_eq!(accepted.keys, Some(list));
    assert_eq!(checked(|_| {}).unwrap().keys, None, "absent: no key cache");
}

#[test]
fn r_147_a_held_list_that_breaks_its_rules_is_malformed() {
    let too_many: Vec<KeyVersion> = (0..=MAX_KEYS).map(|n| held(&format!("k{n}"), 1)).collect();
    let cases = [
        ("a name twice", vec![held("a", 1), held("a", 2)]),
        ("not a key name", vec![held("A", 1)]),
        ("version 0", vec![held("a", 0)]),
        ("too many", too_many),
    ];
    for (case, list) in cases {
        assert_malformed(case, |batch| batch.keys = Some(BatchKeys { held: list }));
    }
}

#[test]
fn r_147_accepted_reads_with_or_without_keys_and_ignores_other_members() {
    let told: PushAccepted =
        serde_json::from_str(r#"{"keys":{"current":[{"name":"a","version":2}]},"later":{}}"#)
            .unwrap();
    assert_eq!(told.keys.unwrap().current, [held("a", 2)]);
    let none: PushAccepted = serde_json::from_str("{}").unwrap();
    assert_eq!(none.keys, None);
}

#[test]
fn lvs_005_a_screen_sharing_member_of_the_wrong_shape_keeps_the_rest_of_accepted() {
    let id = "0190a000-0000-7000-8000-0000000000aa";
    let asked: PushAccepted = serde_json::from_str(&format!(
        r#"{{"screenSharing":{{"setUp":"{id}","later":1}}}}"#
    ))
    .unwrap();
    let set_up = id.parse().unwrap();
    assert_eq!(asked.screen_sharing, Some(ScreenSharingAsk { set_up }));
    let none: PushAccepted = serde_json::from_str("{}").unwrap();
    assert_eq!(none.screen_sharing, None);
    for member in [r#""x""#, r#"{"setUp":7}"#, "null", "[]"] {
        let text = format!(r#"{{"keys":{{"current":[]}},"screenSharing":{member}}}"#);
        let told: PushAccepted = serde_json::from_str(&text).unwrap();
        assert_eq!(told.screen_sharing, None, "{member}");
        assert!(told.keys.is_some(), "{member}");
    }
}

#[test]
fn lvs_005_a_vnc_report_carries_a_password_of_1_to_8_printable_characters_only() {
    let device = "0190a000-0000-7000-8002-000000000001";
    let report = |password: &str| {
        serde_json::from_str::<VncReport>(&format!(
            r#"{{"device":"{device}","request":null,"outcome":"set","password":"{password}"}}"#
        ))
    };
    let read = report("k7Qz2pXw").unwrap();
    assert_eq!(read.outcome, VncOutcome::Set);
    assert_eq!(
        read.password.as_ref().map(VncPassword::expose),
        Some("k7Qz2pXw")
    );
    for refused in ["", "nine-char", "tab\there"] {
        let error = report(refused).err().unwrap().to_string();
        assert!(
            refused.is_empty() || !error.contains(refused),
            "LOG-007: {error}"
        );
    }
    let written = serde_json::to_string(&read).unwrap();
    assert!(written.contains(r#""password":"k7Qz2pXw""#));
}

#[test]
fn r_147_a_fetched_value_crosses_as_base64_and_reads_back_whole() {
    let value = KeyValue::new(Zeroizing::new(vec![0, 255, b'"', b'\n'])).unwrap();
    let fetched = FetchedKey {
        name: "cloudflare.dns".to_owned(),
        version: 7,
        value,
    };
    let text = serde_json::to_string(&fetched).unwrap();
    assert_eq!(
        text,
        r#"{"name":"cloudflare.dns","version":7,"value":"AP8iCg=="}"#
    );
    let read: FetchedKey = serde_json::from_str(&text).unwrap();
    assert_eq!(read.value.expose(), [0, 255, b'"', b'\n']);
}

#[test]
fn r_147_a_value_must_have_1_to_16384_bytes() {
    assert!(KeyValue::new(Zeroizing::new(Vec::new())).is_none());
    assert!(KeyValue::new(Zeroizing::new(vec![1; 16 * 1024])).is_some());
    assert!(KeyValue::new(Zeroizing::new(vec![1; 16 * 1024 + 1])).is_none());
    let error = serde_json::from_str::<FetchedKey>(
        r#"{"name":"a","version":1,"value":"c2VjcmV0LXZhbHVl!"}"#,
    )
    .err()
    .unwrap();
    assert!(!error.to_string().contains("c2VjcmV0"), "{error}");
}

proptest! {
    #[test]
    fn r_147_reading_any_text_as_a_value_never_panics(text in "\\PC{0,64}") {
        if let Some(value) = KeyValue::from_base64(&text) {
            prop_assert_eq!(&*value.to_base64(), text.as_str());
        }
    }

    #[test]
    fn r_147_a_key_name_has_its_one_form(text in "[a-zA-Z0-9_./ -]{0,90}") {
        if is_key_name(&text) {
            prop_assert!((1..=80).contains(&text.len()));
            prop_assert!(text.as_bytes()[0].is_ascii_lowercase());
        }
    }
}

#[test]
fn a_keep_awake_mode_that_cannot_be_read_keeps_the_rest_of_accepted() {
    for (text, mode) in [
        ("never", KeepAwakeMode::Never),
        ("on_mains", KeepAwakeMode::OnMains),
        ("always", KeepAwakeMode::Always),
    ] {
        let told = PushAccepted {
            keep_awake: Some(mode),
            ..PushAccepted::default()
        };
        let written = serde_json::to_value(&told).unwrap();
        assert_eq!(written, serde_json::json!({ "keepAwake": text }));
        let read: PushAccepted = serde_json::from_value(written).unwrap();
        assert_eq!(read, told);
    }
    for member in [r#""sometimes""#, "7", "null", "{}"] {
        let text = format!(r#"{{"keys":{{"current":[]}},"keepAwake":{member}}}"#);
        let told: PushAccepted = serde_json::from_str(&text).unwrap();
        assert_eq!(told.keep_awake, None, "{member}");
        assert!(told.keys.is_some(), "{member}");
    }
}

#[test]
fn a_batch_hands_over_its_keep_awake_state_and_drops_one_it_cannot_read() {
    let sent = |member: &str| {
        let mut batch = serde_json::to_value(super::example()).unwrap();
        batch["keepAwake"] = serde_json::from_str(member).unwrap();
        serde_json::from_value::<Batch>(batch).unwrap().keep_awake
    };
    let held = BatchKeepAwake {
        state: KeepAwakeState::HeldIdle,
    };
    assert_eq!(sent(r#"{"state":"held_idle"}"#), Some(held));
    for later in [r#"{"state":"later"}"#, r#""held""#, "[]"] {
        assert_eq!(sent(later), None, "{later}");
    }
    let accepted = checked(|batch| batch.keep_awake = Some(held)).unwrap();
    assert_eq!(accepted.keep_awake, Some(KeepAwakeState::HeldIdle));
    assert_eq!(checked(|_| {}).unwrap().keep_awake, None);
}
