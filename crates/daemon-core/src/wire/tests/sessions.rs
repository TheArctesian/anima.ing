//! K8 Section 13 (TH200): the references a node reports and the content it gives to one read.

use proptest::prelude::*;
use serde_json::{Value, json};

use super::{Batch, device, now};
use crate::wire::{
    MOST_SESSION_ENTRIES, MOST_SESSION_REFERENCES, RefusalCode, SessionContent, SessionReferences,
    after_sequence,
};

fn reference(id: &str, title: &str) -> Value {
    json!({
        "program": "claude_code",
        "id": id,
        "repository": "github.com/example/anima",
        "title": title,
        "startedAt": "2026-11-08T09:00:00Z",
        "activityAt": "2026-11-08T09:58:41Z",
    })
}

fn references(rows: Vec<Value>) -> SessionReferences {
    serde_json::from_value(json!({ "revision": 3, "sessions": Value::Array(rows) })).unwrap()
}

fn content(entries: Value, state: &str, more: bool) -> SessionContent {
    let mut body = json!({
        "device": device(),
        "read": "0192f5c4-6f1e-7a3b-9c2d-5e8f1a2b3c4e",
        "state": state,
        "more": more,
    });
    body["entries"] = entries;
    serde_json::from_value(body).unwrap()
}

fn entry(sequence: i64, text: &str) -> Value {
    json!({ "sequence": sequence, "content": { "change": "said", "text": text } })
}

#[test]
fn th200_a_list_of_references_fits() {
    let list = references(vec![reference("a1", "Fix the page"), reference("b2", "")]);
    assert!(list.fits());
}

#[test]
fn th200_a_reference_with_a_bad_field_is_refused() {
    let mut bad_program = reference("a1", "t");
    bad_program["program"] = json!("cursor");
    // Grok is a source of the counts of AU-20 only: K8 Section 13 names two programs.
    let mut grok = reference("a1", "t");
    grok["program"] = json!("grok");
    let mut backwards = reference("a1", "t");
    backwards["activityAt"] = json!("2026-11-08T08:00:00Z");
    let mut path = reference("a1", "t");
    path["repository"] = json!("/home/someone/work/app");
    for row in [
        bad_program,
        grok,
        backwards,
        path,
        reference("a/b", "t"),
        reference("", "t"),
        reference("a1", "two\nlines"),
        reference("a1", &"x".repeat(81)),
    ] {
        assert!(!references(vec![row.clone()]).fits(), "{row}");
    }
}

#[test]
fn th200_one_session_twice_or_too_many_is_refused() {
    let twice = references(vec![reference("a1", "t"), reference("a1", "u")]);
    assert!(!twice.fits());
    let many = (0..=MOST_SESSION_REFERENCES)
        .map(|n| reference(&format!("s{n}"), "t"))
        .collect();
    assert!(!references(many).fits());
}

#[test]
fn th200_a_revision_out_of_range_is_refused() {
    let mut list = references(Vec::new());
    for revision in [0, -1, 1 << 53] {
        list.revision = revision;
        assert!(!list.fits(), "{revision}");
    }
}

#[test]
fn th200_a_batch_with_a_malformed_list_is_refused_whole() {
    let mut batch: Value = serde_json::from_str(super::BATCH).unwrap();
    batch["sessionReferences"] =
        json!({ "revision": 1, "sessions": [reference("a1", "bad\u{7}")] });
    let batch: Batch = serde_json::from_value(batch).unwrap();
    assert_eq!(batch.check(device(), now()), Err(RefusalCode::Malformed));
}

#[test]
fn th200_a_batch_carries_its_list_through_the_check() {
    let mut batch: Value = serde_json::from_str(super::BATCH).unwrap();
    batch["sessionReferences"] = json!({ "revision": 1, "sessions": [reference("a1", "t")] });
    let batch: Batch = serde_json::from_value(batch).unwrap();
    let accepted = batch.check(device(), now()).unwrap();
    assert_eq!(accepted.session_references.unwrap().sessions.len(), 1);
}

#[test]
fn th200_content_fits_in_order_past_after() {
    let given = content(json!([entry(4, "a"), entry(9, "b")]), "read", true);
    assert!(given.fits(None));
    assert!(given.fits(Some(3)));
    assert!(!given.fits(Some(4)), "the first entry must be past after");
}

#[test]
fn th200_content_out_of_order_or_too_large_is_refused() {
    assert!(!content(json!([entry(5, "a"), entry(5, "b")]), "read", false).fits(None));
    assert!(!content(json!([entry(6, "a"), entry(5, "b")]), "read", false).fits(None));
    assert!(!content(json!([entry(0, "a")]), "read", false).fits(None));
    let big = "x".repeat(32 * 1024);
    assert!(!content(json!([entry(1, &big)]), "read", false).fits(None));
    let many: Vec<Value> = (1..=i64::try_from(MOST_SESSION_ENTRIES).unwrap() + 1)
        .map(|n| entry(n, "a"))
        .collect();
    assert!(!content(json!(many), "read", false).fits(None));
    let not_object = json!([{ "sequence": 1, "content": "text" }]);
    assert!(!content(not_object, "read", false).fits(None));
    let nul = json!([{ "sequence": 1, "content": { "text": "a\u{0}b" } }]);
    assert!(!content(nul, "read", false).fits(None));
}

#[test]
fn th200_a_gone_session_carries_nothing() {
    assert!(content(json!([]), "gone", false).fits(None));
    assert!(!content(json!([entry(1, "a")]), "gone", false).fits(None));
    assert!(!content(json!([]), "gone", true).fits(None));
}

/// R-769: a node that does not share its content says so, and sends none of it.
#[test]
fn th202_a_session_that_is_not_shared_carries_nothing() {
    assert!(content(json!([]), "not_shared", false).fits(None));
    assert!(!content(json!([entry(1, "a")]), "not_shared", false).fits(None));
    assert!(!content(json!([]), "not_shared", true).fits(None));
    for spelling in ["notshared", "NOT_SHARED", "NotShared", "not-shared"] {
        let body = json!({
            "device": device(),
            "read": "0192f5c4-6f1e-7a3b-9c2d-5e8f1a2b3c4e",
            "state": spelling,
        });
        assert!(
            serde_json::from_value::<SessionContent>(body).is_err(),
            "{spelling}"
        );
    }
}

#[test]
fn th200_after_is_a_bounded_decimal() {
    assert_eq!(after_sequence("0"), Some(0));
    assert_eq!(after_sequence("120"), Some(120));
    assert_eq!(after_sequence("9007199254740991"), Some((1 << 53) - 1));
    for bad in [
        "",
        "-1",
        "+1",
        "1e3",
        " 1",
        "9007199254740992",
        "99999999999999999",
    ] {
        assert_eq!(after_sequence(bad), None, "{bad}");
    }
}

proptest! {
    #[test]
    fn th200_any_content_body_parses_or_is_refused_without_panic(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        if let Ok(given) = serde_json::from_slice::<SessionContent>(&bytes) {
            let _ = given.fits(None);
        }
    }

    #[test]
    fn th200_any_reference_list_parses_or_is_refused_without_panic(text in "\\PC{0,300}") {
        if let Ok(list) = serde_json::from_str::<SessionReferences>(&text) {
            let _ = list.fits();
        }
    }

    #[test]
    fn th200_content_that_fits_is_in_order_bounded_and_past_after(
        sequences in proptest::collection::vec(0_i64..200, 0..80),
        after in proptest::option::of(0_i64..100),
    ) {
        let entries: Vec<Value> = sequences.iter().map(|n| entry(*n, "a")).collect();
        let given = content(json!(entries), "read", false);
        if given.fits(after) {
            prop_assert!(given.entries.len() <= MOST_SESSION_ENTRIES);
            prop_assert!(given.entries.windows(2).all(|pair| pair[0].sequence < pair[1].sequence));
            prop_assert!(given.entries.iter().all(|one| one.sequence > after.unwrap_or(0)));
        }
    }

    #[test]
    fn th200_after_gives_back_what_it_reads(sequence in 0_i64..(1 << 53)) {
        prop_assert_eq!(after_sequence(&sequence.to_string()), Some(sequence));
    }
}
