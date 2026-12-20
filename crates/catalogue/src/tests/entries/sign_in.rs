//! How a person first signs in (HOST-072, task H324): an entry that a person wrote says it, and
//! the static test refuses a value that Hosting does not show, a log of no service and a note
//! that is not short plain text.

use crate::{
    Code,
    tests::{codes, with_entry},
};

const SIGN_IN: &str = r#""sign_in": { "kind": "first-visit", "note": "The first account that signs up is the administrator." },"#;

fn with_sign_in(sign_in: &str) -> Vec<Code> {
    codes(&with_entry(SIGN_IN, sign_in))
}

#[test]
fn h324_each_kind_of_sign_in_with_a_plain_note_passes() {
    for sign_in in [
        r#""shown_once": { "NOTES_SECRET": "Password to sign in" }, "sign_in": { "kind": "shown-once", "variable": "NOTES_SECRET", "note": "Sign in as admin@example.org with this password." },"#,
        r#""sign_in": { "kind": "fixed-password", "note": "Sign in as admin with the first password in its documentation, then change it." },"#,
        r#""sign_in": { "kind": "container-log", "service": "notes", "note": "The log of the container gives the first password." },"#,
        r#""sign_in": { "kind": "none", "note": "No sign-in: whoever reaches the page uses it." },"#,
    ] {
        assert_eq!(with_sign_in(sign_in), [], "{sign_in}");
    }
}

#[test]
fn h324_a_sign_in_that_hosting_cannot_say_is_refused() {
    let long = format!(
        r#""sign_in": {{ "kind": "none", "note": "{}" }},"#,
        "A".repeat(121)
    );
    for sign_in in [
        "",
        r#""sign_in": { "kind": "shown-once", "variable": "NOTES_SECRET", "note": "Sign in with this password." },"#,
        r#""sign_in": { "kind": "container-log", "service": "other", "note": "The log gives the password." },"#,
        r#""sign_in": { "kind": "first-visit", "note": "<b>Sign up</b> first." },"#,
        r#""sign_in": { "kind": "first-visit", "note": "**Sign up** first." },"#,
        r#""sign_in": { "kind": "first-visit", "note": "" },"#,
        &long,
    ] {
        assert_eq!(
            with_sign_in(sign_in),
            [Code::SignInNotDescribed],
            "{sign_in}"
        );
    }
    let unknown = r#""sign_in": { "kind": "magic-link", "note": "A link." },"#;
    assert_eq!(with_sign_in(unknown), [Code::EntryNotReadable]);
}
