//! The words for each code and each state, and never those of the program.
use super::*;

const CODES: [&str; 15] = [
    "not_found",
    "name_taken",
    "bad_name",
    "bad_folder_name",
    "bad_password",
    "weak_password",
    "too_many",
    "in_use",
    "not_confirmed",
    "changed",
    "still_open",
    "has_people",
    "bad_copy",
    "not_running",
    "bad_request",
];

#[tokio::test]
async fn a_refusal_has_our_words() {
    let general = words::refusal("sharing-person-add", "");
    let mut all = Vec::new();
    for code in CODES {
        let error = ask(&Fake::refuses(code), "sharing-person-add", new_person()).await;
        let text = error.expect_err(code).to_string();
        assert_eq!(text, words::refusal("sharing-person-add", code));
        assert_ne!(text, general, "{code}");
        all.push(text);
    }
    all.sort();
    all.dedup();
    assert_eq!(
        all.len(),
        CODES.len(),
        "each code has a sentence of its own"
    );
    for code in ["failed", "a code of a later version"] {
        let error = ask(&Fake::refuses(code), "sharing-list", json!({})).await;
        assert_eq!(error.expect_err(code).to_string(), general);
    }
}

/// The connections that are open go on. Only a new person can be refused before the save.
#[tokio::test]
async fn connections_that_did_not_end_ask_for_a_restart() {
    let password = json!({"person":PERSON,"password":PASSWORD});
    let folders = json!({"person":PERSON,"folders":[]});
    let person = json!({"person":PERSON,"confirm":"Anna","confirmed":true});
    let network = json!({"network":{"interface":"eth0","router":"aa:aa:aa:aa:aa:01"}});
    for (operation, args, saved) in [
        ("sharing-person-add", new_person(), false),
        ("sharing-password-set", password, true),
        ("sharing-folders-set", folders, true),
        ("sharing-person-remove", person, true),
        ("sharing-network-set", network, true),
        ("sharing-network-clear", json!({"confirmed":true}), true),
    ] {
        let error = ask(&Fake::refuses("still_open"), operation, args).await;
        let text = error.expect_err(operation).to_string();
        assert_eq!(text.contains("saved"), saved, "{operation}: {text}");
        assert!(text.contains("Restart the server"), "{operation}: {text}");
    }
}

#[tokio::test]
async fn each_state_has_its_own_words_after_a_change_too() {
    let mut all = Vec::new();
    for state in ["off", "no_network", "away", "on", "failed", "still_open"] {
        let fake = Fake::done(&json!({"id":null,"state":state}));
        let args = json!({"confirmed":true});
        let answer = ask(&fake, "sharing-network-clear", args).await;
        let words = words::state(state);
        let expected = json!({"id":null,"state":state,"words":words});
        assert_eq!(answer.expect(state), expected);
        all.push(words);
    }
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 6);
    let later = Fake::done(&json!({"id":PERSON,"state":"a state of a later version"}));
    let answer = ask(&later, "sharing-person-add", new_person()).await;
    let answer = answer.expect("saved");
    assert_eq!(answer["state"], "unknown");
    assert_eq!(answer["words"], words::state("unknown"));
}

#[tokio::test]
async fn a_program_that_is_absent_is_told_as_such() {
    let error = ask(&Fake::absent(), "sharing-list", json!({})).await;
    assert_eq!(error.expect_err("absent").to_string(), INSTALLED.absent);
}
