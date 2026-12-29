//! The generated values that a person types (OD-HOST-127, task H288): the entries that sign in
//! with one or give an API key name it, and the static test refuses a name that is not generated
//! and a label that is not short plain text.

use super::{entry, recipe};
use crate::{
    Code,
    tests::{codes, sound, with_entry},
};

const GENERATED: &str = r#""generated": ["NOTES_SECRET"],"#;

/// Each entry that names a value, with the one variable that it names.
const NAMED: [(&str, &str); 15] = [
    ("code-server", "PASSWORD"),
    ("hermes-agent", "HERMES_DASHBOARD_BASIC_AUTH_PASSWORD"),
    ("khoj", "KHOJ_ADMIN_PASSWORD"),
    ("langflow", "LANGFLOW_SUPERUSER_PASSWORD"),
    ("litellm", "LITELLM_MASTER_KEY"),
    ("open-notebook", "OPEN_NOTEBOOK_PASSWORD"),
    ("openclaw", "OPENCLAW_GATEWAY_TOKEN"),
    ("pihole", "WEB_PASSWORD"),
    ("ragflow", "ADMIN_DEFAULT_PASSWORD"),
    ("crawl4ai", "CRAWL4AI_API_TOKEN"),
    ("docling-serve", "DOCLING_SERVE_API_KEY"),
    ("qdrant", "QDRANT_API_KEY"),
    ("speaches", "API_KEY"),
    ("weaviate", "WEAVIATE_API_KEY"),
    ("whisper-asr", "API_KEY"),
];

fn named(folder: &str) -> Vec<String> {
    entry(&recipe(folder))
        .anima
        .shown_once
        .into_keys()
        .collect()
}

#[test]
fn h288_each_sign_in_value_and_api_key_is_named_and_nothing_internal() {
    for (folder, variable) in NAMED {
        assert_eq!(named(folder), [variable], "{folder}");
    }
    // A database password, a signing key and the token of the ARTEX runner are not typed.
    for folder in ["artex", "dawarich", "postgresql"] {
        assert_eq!(named(folder), Vec::<String>::new(), "{folder}");
    }
    let khoj = entry(&recipe("khoj")).anima.shown_once;
    assert!(khoj["KHOJ_ADMIN_PASSWORD"].contains("username@example.com"));
}

#[test]
fn h288_a_named_value_with_a_plain_label_passes() {
    let named = with_entry(
        GENERATED,
        r#""generated": ["NOTES_SECRET"], "shown_once": { "NOTES_SECRET": "Password of admin@example.org at /admin" },"#,
    );
    assert_eq!(codes(&named), codes(&sound()));
}

#[test]
fn h288_a_named_value_that_is_not_generated_is_refused() {
    let other = with_entry(
        GENERATED,
        r#""generated": ["NOTES_SECRET"], "shown_once": { "NOTES_KEY": "API key" },"#,
    );
    assert!(codes(&other).contains(&Code::ShownNotPermitted));
}

#[test]
fn h288_a_label_that_is_not_short_plain_text_is_refused() {
    let long = "A".repeat(61);
    for label in [
        "",
        " Padded",
        "<b>Password</b>",
        "**Password**",
        "Pass\\nword",
        &long,
    ] {
        let shown = format!(
            r#""generated": ["NOTES_SECRET"], "shown_once": {{ "NOTES_SECRET": "{label}" }},"#
        );
        let refused = with_entry(GENERATED, &shown);
        assert!(
            codes(&refused).contains(&Code::ShownNotPermitted),
            "{label}"
        );
    }
}
