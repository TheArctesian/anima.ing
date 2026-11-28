use std::fmt::{Debug, Display};

use static_assertions::assert_not_impl_any;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::wire::{PushAccepted, VncOutcome, VncPassword, VncReport};

assert_not_impl_any!(VncPassword: Debug, Display, Clone, PartialEq);
assert_not_impl_any!(VncReport: Debug, Display, Clone);

const REQUEST: &str = "0192f5c4-6f1e-7a3b-9c2d-5e8f1a2b3c4e";

fn device() -> Uuid {
    "0192f5c4-6f1e-7a3b-9c2d-5e8f1a2b3c4d".parse().unwrap()
}

fn password(text: &str) -> VncPassword {
    VncPassword::new(Zeroizing::new(text.to_owned())).unwrap()
}

#[test]
fn lvs_accepted_names_the_open_request_and_ignores_other_members() {
    let text = format!(r#"{{"screenSharing":{{"setUp":"{REQUEST}","later":1}},"other":{{}}}}"#);
    let accepted: PushAccepted = serde_json::from_str(&text).unwrap();
    assert_eq!(
        accepted.screen_sharing.unwrap().set_up,
        Some(REQUEST.parse().unwrap())
    );
    let none: PushAccepted = serde_json::from_str("{}").unwrap();
    assert_eq!(none.screen_sharing, None);
}

#[test]
fn lvs_a_screen_sharing_member_that_does_not_read_keeps_the_rest_of_accepted() {
    let text = r#"{"keys":{"current":[]},"screenSharing":{"setUp":"not a uuid"}}"#;
    let accepted: PushAccepted = serde_json::from_str(text).unwrap();
    assert_eq!(accepted.screen_sharing, None);
    assert!(accepted.keys.is_some());
}

#[test]
fn lvs_005_a_set_report_carries_the_password_and_the_request() {
    let report = VncReport::set(
        device(),
        Some(REQUEST.parse().unwrap()),
        password("abcd2345"),
    );
    let body: serde_json::Value = serde_json::to_value(&report).unwrap();
    assert_eq!(
        body,
        serde_json::json!({
            "device": device(),
            "request": REQUEST,
            "outcome": "set",
            "password": "abcd2345",
        })
    );
}

#[test]
fn lvs_002_an_outcome_without_a_password_has_no_password_member_and_may_have_no_request() {
    let report = VncReport::without_password(device(), None, VncOutcome::NoServer);
    let body: serde_json::Value = serde_json::to_value(&report).unwrap();
    assert_eq!(
        body,
        serde_json::json!({ "device": device(), "request": null, "outcome": "no_server" })
    );
    let failed = VncReport::without_password(device(), None, VncOutcome::Failed);
    assert_eq!(serde_json::to_value(&failed).unwrap()["outcome"], "failed");
}

#[test]
fn lvs_005_a_report_reads_back_and_says_whether_its_members_agree() {
    let text = format!(
        r#"{{"device":"{}","request":null,"outcome":"set","password":"abcd2345"}}"#,
        device()
    );
    let report: VncReport = serde_json::from_str(&text).unwrap();
    assert!(report.is_whole());
    assert_eq!(report.password.unwrap().expose(), "abcd2345");
    let lacking = format!(
        r#"{{"device":"{}","request":null,"outcome":"set"}}"#,
        device()
    );
    assert!(
        !serde_json::from_str::<VncReport>(&lacking)
            .unwrap()
            .is_whole()
    );
}

#[test]
fn lvs_003_a_password_is_eight_printable_characters_and_a_refusal_holds_no_text() {
    for wrong in ["abc", "abcd23456", "abcd 234", "abcdé23"] {
        assert!(
            VncPassword::new(Zeroizing::new(wrong.to_owned())).is_none(),
            "{wrong}"
        );
    }
    let text = format!(
        r#"{{"device":"{}","request":null,"outcome":"set","password":"secret-too-long"}}"#,
        device()
    );
    let error = serde_json::from_str::<VncReport>(&text).err().unwrap();
    assert!(!error.to_string().contains("secret"), "{error}");
}
