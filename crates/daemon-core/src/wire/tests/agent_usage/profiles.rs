//! The `profile` of an account (K8 Section 4, OD-E37): a handle of the person's choice, checked
//! before the hub keeps it, and in no `Debug` and no decoding error (LOG-007).

use super::accounts::{KEY, account, with_accounts};
use super::*;
use crate::agent_usage::account::{ProfileHandle, is_profile};
use crate::wire::BatchAccount;

#[test]
fn r_profilehandle_an_account_reaches_the_hub_with_its_profile() {
    let mut one = account("codex");
    one.profile = ProfileHandle::parse("work-2");
    let usage = checked(with_accounts(vec![one]))
        .unwrap()
        .agent_usage
        .unwrap();
    let accounts = usage.accounts.unwrap();
    assert_eq!(
        accounts[0].profile.as_ref().map(ProfileHandle::reveal),
        Some("work-2")
    );
}

#[test]
fn r_profilehandle_a_text_that_is_not_a_handle_does_not_decode() {
    for bad in [
        "",
        "usual",
        "Work",
        "-work",
        "work_2",
        "work 2",
        "wörk",
        "work\n",
        &"a".repeat(33),
    ] {
        let text = format!(r#"{{"source":"codex","key":"{KEY}","profile":"{bad}"}}"#);
        let error = serde_json::from_str::<BatchAccount>(&text);
        assert!(error.is_err(), "{bad:?} is refused");
    }
    let text = format!(r#"{{"source":"codex","key":"{KEY}","profile":"a","limits":[]}}"#);
    let one: BatchAccount = serde_json::from_str(&text).unwrap();
    assert_eq!(
        serde_json::to_string(&one).unwrap(),
        text,
        "the same text back"
    );
}

#[test]
fn r_profilehandle_the_handle_is_in_no_debug_and_no_decoding_error() {
    let mut one = account("codex");
    one.profile = ProfileHandle::parse("secret-7f3a");
    let shown = format!("{one:?}");
    assert!(shown.contains("ProfileHandle(..)"), "{shown}");
    assert!(!shown.contains("secret-7f3a"), "{shown}");
    let text = format!(r#"{{"source":"codex","key":"{KEY}","profile":"Secret-7f3a"}}"#);
    let error = serde_json::from_str::<BatchAccount>(&text)
        .unwrap_err()
        .to_string();
    assert!(!error.contains("ecret-7f3a"), "{error}");
}

proptest! {
    #[test]
    fn r_profilehandle_the_check_takes_any_text_and_keeps_its_alphabet(text in "\\PC{0,40}") {
        if is_profile(&text) {
            prop_assert!(!text.is_empty() && text.len() <= 32 && text != "usual");
            prop_assert!(text.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'));
            prop_assert!(!text.starts_with('-'));
        }
    }

    #[test]
    fn r_profilehandle_each_handle_of_the_runner_passes(text in "[a-z0-9][a-z0-9-]{0,31}") {
        prop_assert_eq!(is_profile(&text), text != "usual");
    }
}
