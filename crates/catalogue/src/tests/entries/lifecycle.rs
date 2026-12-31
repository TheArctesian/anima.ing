//! The revision of an entry, its deprecation and the notes of each version (task H316): the
//! static test refuses a revision of 0, a deprecation with no plain note or with a replacement
//! that is not a sound entry, and notes that are not short plain text.

use crate::{
    Code, Recipe, replacements,
    tests::{ENTRY, codes, replaced, sound, with_entry},
};

const REVISION: &str = r#""revision": 1,"#;

fn with_members(members: &str) -> Vec<Code> {
    codes(&with_entry(REVISION, members))
}

#[test]
fn h316_a_revision_a_deprecation_and_notes_of_plain_text_pass() {
    for members in [
        r#""revision": 7,"#,
        r#""revision": 2, "deprecated": { "note": "Notes 2 has its own entry now." },"#,
        r#""revision": 2, "deprecated": { "replacement": "notes-two", "note": "Use Notes 2." },"#,
        r#""revision": 1, "version_notes": [
          { "version": "1.2.3", "note": "Fixes the export of a folder. The search is faster." },
          { "version": "v1.2.2", "note": "Adds tags (labels) to a note." }
        ],"#,
    ] {
        assert_eq!(with_members(members), [], "{members}");
    }
}

#[test]
fn h316_a_member_that_the_page_cannot_show_is_refused() {
    let long = |most: usize| "A".repeat(most + 1);
    let refused = [
        ("", Code::RevisionNotPermitted),
        (r#""revision": 0,"#, Code::RevisionNotPermitted),
        (r#""revision": -1,"#, Code::EntryNotReadable),
        (
            r#""revision": 2, "deprecated": { "note": "" },"#,
            Code::DeprecatedNotPermitted,
        ),
        (
            r#""revision": 2, "deprecated": { "note": "Use <a href=x>Notes 2</a>." },"#,
            Code::DeprecatedNotPermitted,
        ),
        (
            &format!(
                r#""revision": 2, "deprecated": {{ "note": "{}" }},"#,
                long(120)
            ),
            Code::DeprecatedNotPermitted,
        ),
        (
            r#""revision": 2, "deprecated": { "replacement": "notes", "note": "Use Notes." },"#,
            Code::DeprecatedNotPermitted,
        ),
        (
            r#""revision": 2, "deprecated": { "replacement": "Notes Two", "note": "Use Notes 2." },"#,
            Code::DeprecatedNotPermitted,
        ),
        (
            r#""revision": 1, "version_notes": [{ "version": "1.2.3", "note": "A." }, { "version": "1.2.3", "note": "B." }],"#,
            Code::VersionNotesNotPermitted,
        ),
        (
            r#""revision": 1, "version_notes": [{ "version": "1.2 3", "note": "A fix." }],"#,
            Code::VersionNotesNotPermitted,
        ),
        (
            r#""revision": 1, "version_notes": [{ "version": "1.2.3", "note": "- **Faster** search" }],"#,
            Code::VersionNotesNotPermitted,
        ),
        (
            &format!(
                r#""revision": 1, "version_notes": [{{ "version": "1.2.3", "note": "{}" }}],"#,
                long(300)
            ),
            Code::VersionNotesNotPermitted,
        ),
    ];
    for (members, code) in refused {
        assert_eq!(with_members(members), [code], "{members}");
    }
}

#[test]
fn h316_a_replacement_is_an_entry_of_the_catalogue_that_is_not_deprecated() {
    let deprecated = |folder: &str, replacement: &str| Recipe {
        folder: folder.to_owned(),
        entry: Some(replaced(
            ENTRY,
            REVISION,
            &format!(
                r#""revision": 2, "deprecated": {{ "replacement": "{replacement}", "note": "Use it." }},"#
            ),
        )),
        ..sound()
    };
    let refused = |recipes: &[Recipe]| -> Vec<String> {
        (replacements(recipes).into_iter())
            .inspect(|finding| assert_eq!(finding.code, Code::ReplacementNotPermitted))
            .map(|finding| finding.recipe)
            .collect()
    };
    let old = deprecated("old-notes", "notes");
    assert_eq!(refused(&[sound(), old.clone()]), Vec::<String>::new());
    assert_eq!(
        refused(std::slice::from_ref(&old)),
        ["old-notes"],
        "no such entry"
    );
    let also_old = deprecated("notes", "other");
    assert_eq!(
        refused(&[also_old, old]),
        ["notes", "old-notes"],
        "a deprecated replacement, and no entry other"
    );
}
