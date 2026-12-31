//! K8 Section 14 (TH205): the sign-in report of a node and the one copy of a login file. The
//! parsers get hostile input; no error or `Debug` text holds a byte of a sign-in (LOG-007).

use std::collections::BTreeSet;

use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{Value, json};
use static_assertions::assert_not_impl_any;
use zeroize::Zeroizing;

use super::{Batch, device, now};
use crate::wire::{
    MAX_SIGN_IN_BYTES, PushAccepted, RefusalCode, SignInBytes, SignInCopy, SignInCopyState,
    SignInRequest, SignInText, SignIns, is_one_object,
};

assert_not_impl_any!(SignInBytes: std::fmt::Debug, std::fmt::Display, Clone, PartialEq, serde::Serialize);
assert_not_impl_any!(SignInText: std::fmt::Debug, std::fmt::Display, Clone, PartialEq, serde::Serialize);
assert_not_impl_any!(SignInCopy: std::fmt::Debug, Clone);

const SECRET: &str = "SECRET-refresh-token-5b1e";
const REQUEST: &str = "0192f5c4-6f1e-4a3b-9c2d-5e8f1a2b3c99";

fn report(rows: &Value) -> Value {
    json!({ "revision": 3, "programs": rows })
}

fn row(program: &str, state: &str, copy: &str) -> Value {
    json!({ "program": program, "state": state, "copy": copy })
}

fn batch_with(sign_ins: Value) -> Batch {
    let mut batch = serde_json::to_value(super::example()).unwrap();
    batch["signIns"] = sign_ins;
    serde_json::from_value(batch).unwrap()
}

fn copy_body(state: &str, sign_in: Option<&str>) -> Value {
    let mut body =
        json!({ "device": device(), "request": REQUEST, "program": "codex", "state": state });
    if let Some(text) = sign_in {
        body["signIn"] = json!(text);
    }
    body
}

fn parsed(body: &Value) -> Option<SignInCopy> {
    serde_json::from_value(body.clone()).ok()
}

#[test]
fn k8_14_2_a_report_rides_in_the_batch_in_the_k8_spelling() {
    let sent = report(&json!([
        row("claude_code", "signed_in", "permitted"),
        row("codex", "signed_out", "off"),
    ]));
    let batch = batch_with(sent.clone());
    let accepted = batch.clone().check(device(), now()).unwrap();
    let kept = accepted.sign_ins.unwrap();
    assert_eq!(kept.revision, 3);
    assert_eq!(serde_json::to_value(&kept).unwrap(), sent);
    let text = serde_json::to_string(&batch).unwrap();
    assert!(text.contains(r#""signIns":{"revision":3"#), "{text}");
    let answer: PushAccepted =
        serde_json::from_value(json!({ "signIns": { "revision": 3 } })).unwrap();
    assert_eq!(answer.sign_ins.map(|receipt| receipt.revision), Some(3));
}

#[test]
fn k8_14_2_a_report_that_breaks_a_rule_refuses_the_batch() {
    let five: Vec<Value> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|name| row(name, "unknown", "off"))
        .collect();
    for (case, sent) in [
        ("revision 0", json!({ "revision": 0, "programs": [] })),
        (
            "revision past 2^53",
            json!({ "revision": 9_007_199_254_740_992_i64, "programs": [] }),
        ),
        ("five rows", report(&json!(five))),
        (
            "two rows of one program",
            report(&json!([
                row("codex", "signed_in", "off"),
                row("codex", "unknown", "off")
            ])),
        ),
        (
            "a program that is no word",
            report(&json!([row("../codex", "signed_in", "off")])),
        ),
        (
            "an empty program",
            report(&json!([row("", "unknown", "off")])),
        ),
    ] {
        assert_eq!(
            batch_with(sent).check(device(), now()).err(),
            Some(RefusalCode::Malformed),
            "{case}"
        );
    }
    let mut batch = serde_json::to_value(super::example()).unwrap();
    batch["signIns"] = report(&json!([row("codex", "logged_in", "off")]));
    assert!(
        serde_json::from_value::<Batch>(batch).is_err(),
        "a state that K8 does not name does not parse"
    );
}

#[test]
fn k8_14_2_a_program_the_hub_does_not_know_fits_and_is_kept_for_the_hub_to_drop() {
    let sent = report(&json!([
        row("gemini_cli", "signed_in", "off"),
        row("codex", "unknown", "unsupported")
    ]));
    let accepted = batch_with(sent).check(device(), now()).unwrap();
    assert_eq!(accepted.sign_ins.unwrap().programs.len(), 2);
}

#[test]
fn k8_14_5_a_sign_in_is_present_exactly_with_sent() {
    let bytes = SignInBytes::new(Zeroizing::new(br#"{"token":"x"}"#.to_vec())).unwrap();
    let text = bytes.to_text();
    let request = SignInRequest {
        request: REQUEST.parse().unwrap(),
        program: "codex".to_owned(),
    };
    let written = serde_json::to_value(SignInCopy::sent(device(), &request, &bytes)).unwrap();
    let encoded = written["signIn"].as_str().unwrap().to_owned();
    assert_eq!(
        text.decode().map(|again| again.expose().to_vec()),
        Some(bytes.expose().to_vec())
    );
    assert!(parsed(&copy_body("sent", Some(&encoded))).unwrap().fits());
    assert!(!parsed(&copy_body("sent", None)).unwrap().fits());
    assert!(!parsed(&copy_body("off", Some(&encoded))).unwrap().fits());
    assert!(parsed(&copy_body("missing", None)).unwrap().fits());
    assert!(parsed(&copy_body("exploded", None)).is_none());
}

#[test]
fn k8_14_5_a_wrong_base64_or_a_wrong_length_decodes_to_nothing() {
    let over = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        vec![b'a'; MAX_SIGN_IN_BYTES + 1],
    );
    for bad in ["", "%%%", "YQ", "YWJj\n", &over] {
        let copy = parsed(&copy_body("sent", Some(bad))).unwrap();
        assert!(
            copy.sign_in.as_ref().and_then(SignInText::decode).is_none(),
            "{bad:.8}"
        );
    }
    assert!(SignInBytes::new(Zeroizing::new(Vec::new())).is_none());
    assert!(SignInBytes::new(Zeroizing::new(vec![1; MAX_SIGN_IN_BYTES])).is_some());
    assert!(SignInBytes::new(Zeroizing::new(vec![1; MAX_SIGN_IN_BYTES + 1])).is_none());
}

#[test]
fn log_007_a_refused_sign_in_and_a_request_print_no_secret() {
    let mut text = copy_body("sent", None);
    text["signIn"] = json!({ "token": SECRET });
    let error = serde_json::from_value::<SignInCopy>(text).err().unwrap();
    assert!(!error.to_string().contains(SECRET), "{error}");
    let request = SignInRequest {
        request: REQUEST.parse().unwrap(),
        program: "codex".to_owned(),
    };
    let printed = format!("{request:?}");
    assert!(!printed.contains(REQUEST), "{printed}");
}

#[test]
fn k8_14_4_one_json_object_is_a_sign_in_and_nothing_else_is() {
    assert!(is_one_object(br#"{"a":{"b":[1,2,"c"]},"d":null}"#));
    assert!(is_one_object(b"{}"));
    for bad in [
        &b"[]"[..],
        b"\"text\"",
        b"null",
        b"{",
        b"{} {}",
        b"{\"a\":\xff}",
        b"",
    ] {
        assert!(!is_one_object(bad), "{:?}", String::from_utf8_lossy(bad));
    }
}

/// Names of programs, each with whether it is a program word (K8 Section 14.2).
const PROGRAMS: &[(&str, bool)] = &[
    ("codex", true),
    ("claude_code", true),
    ("gemini_cli", true),
    ("kimi", true),
    ("other_program", true),
    ("../codex", false),
    ("", false),
];

/// The bytes of `body`, with one byte set by `change`.
fn changed(body: &Value, change: Option<(prop::sample::Index, u8)>) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(body).unwrap();
    if let Some((at, byte)) = change {
        let at = at.index(bytes.len());
        bytes[at] = byte;
    }
    bytes
}

proptest! {
    /// A copy body with valid and wrong members, and in half of the cases one changed byte.
    #[test]
    fn th205_any_copy_body_parses_or_is_refused_without_panic(
        (program, word) in select(PROGRAMS),
        state in select(vec!["sent", "off", "missing", "too_large"]),
        sign_in in proptest::option::of("([A-Za-z0-9+/]{4}){0,20}={0,2}"),
        change in proptest::option::of(any::<(prop::sample::Index, u8)>()),
    ) {
        let mut body = copy_body(state, sign_in.as_deref());
        body["program"] = json!(program);
        let read = serde_json::from_slice::<SignInCopy>(&changed(&body, change)).ok();
        if change.is_none() {
            let fits = read.as_ref().map(SignInCopy::fits);
            prop_assert_eq!(fits, Some(word && sign_in.is_some() == (state == "sent")));
        }
        if let Some(copy) = read {
            if copy.fits() {
                prop_assert_eq!(copy.sign_in.is_some(), copy.state == SignInCopyState::Sent);
            }
            if let Some(decoded) = copy.sign_in.as_ref().and_then(SignInText::decode) {
                prop_assert!((1..=MAX_SIGN_IN_BYTES).contains(&decoded.expose().len()));
            }
        }
    }

    /// A report with valid and wrong rows, and in half of the cases one changed byte.
    #[test]
    fn th205_any_report_parses_or_is_refused_without_panic(
        revision in prop_oneof![
            select(vec![-1, 0, 1, (1_i64 << 53) - 1, 1_i64 << 53]),
            1..1_000_i64,
        ],
        rows in proptest::collection::vec(select(PROGRAMS), 0..6),
        change in proptest::option::of(any::<(prop::sample::Index, u8)>()),
    ) {
        let sent: Vec<Value> = rows.iter().map(|(name, _)| row(name, "unknown", "off")).collect();
        let body = json!({ "revision": revision, "programs": sent });
        let read = serde_json::from_slice::<SignIns>(&changed(&body, change)).ok();
        if change.is_none() {
            let names: BTreeSet<_> = rows.iter().map(|(name, _)| name).collect();
            let fits = (1..1_i64 << 53).contains(&revision)
                && rows.len() <= 4
                && names.len() == rows.len()
                && rows.iter().all(|(_, word)| *word);
            prop_assert_eq!(read.as_ref().map(SignIns::fits), Some(fits));
        }
        if let Some(list) = read
            && list.fits()
        {
            prop_assert!(list.programs.len() <= 4);
            prop_assert!((1..=(1_i64 << 53) - 1).contains(&list.revision));
        }
    }

    #[test]
    fn th205_any_base64_decodes_to_bounded_bytes_or_nothing(text in "[A-Za-z0-9+/=]{0,200}") {
        let copy = parsed(&copy_body("sent", Some(&text))).unwrap();
        if let Some(bytes) = copy.sign_in.as_ref().and_then(SignInText::decode) {
            prop_assert!(!bytes.expose().is_empty());
        }
    }
}
