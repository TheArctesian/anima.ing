//! A deprecated entry is listed only while its replacement is a sound entry (task H316).

use catalogue::Recipe;

use super::{ids, listed};

/// The recipe `folder` with a deprecation that names `replacement`.
fn deprecate(recipes: &mut [Recipe], folder: &str, replacement: &str) {
    let recipe = (recipes.iter_mut())
        .find(|recipe| recipe.folder == folder)
        .expect("shipped");
    let text = recipe.entry.take().expect("an entry");
    let deprecation = format!(
        r#""revision": 1, "deprecated": {{ "replacement": "{replacement}", "note": "Use it." }},"#
    );
    assert!(text.contains(r#""revision": 1,"#), "{folder}");
    recipe.entry = Some(text.replacen(r#""revision": 1,"#, &deprecation, 1));
}

#[test]
fn h316_a_deprecated_entry_is_listed_only_while_its_replacement_is_a_sound_entry() {
    let mut recipes = catalogue::shipped();
    deprecate(&mut recipes, "kokoro", "speaches");
    deprecate(&mut recipes, "heimdall", "no-such-entry");
    deprecate(&mut recipes, "freshrss", "heimdall");
    let found = listed(recipes);
    let listed = ids(&found);
    assert!(listed.contains(&"kokoro"), "{listed:?}");
    assert!(!listed.contains(&"heimdall"), "no such replacement");
    assert!(!listed.contains(&"freshrss"), "a deprecated replacement");
}
