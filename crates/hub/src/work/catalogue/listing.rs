//! The entries that the hub lists: each recipe that passes the static test of task H36.

use catalogue::{Recipe, check, entry::Entry};

use super::model::Listed;

/// The name of each variable of an example environment file, never a value.
fn variable_names(example: &str) -> Vec<String> {
    example
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(name, _)| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

fn listed_one(recipe: Recipe) -> Option<Listed> {
    if !check(&recipe).is_empty() {
        return None;
    }
    let metadata = recipe.entry.as_deref()?;
    let entry: Entry = serde_json::from_str(metadata).ok()?;
    let compose = recipe.compose?;
    let environment = recipe.environment?;
    Some(Listed {
        entry,
        revision: catalogue::overrides::recipe_revision(
            [metadata, &compose, &environment],
            &recipe.gpu_forms,
        ),
        compose,
        variables: variable_names(&environment),
        environment,
        gpu_forms: recipe.gpu_forms,
    })
}

/// A recipe with a finding is not listed (HOST-047), and neither is a deprecated recipe whose
/// replacement is not a sound entry of the catalogue (task H316).
pub(super) fn listed(recipes: Vec<Recipe>) -> Vec<Listed> {
    let refused: Vec<String> = (catalogue::replacements(&recipes).into_iter())
        .map(|finding| finding.recipe)
        .collect();
    let mut found: Vec<Listed> = (recipes.into_iter())
        .filter(|recipe| !refused.contains(&recipe.folder))
        .filter_map(listed_one)
        .collect();
    found.sort_by(|left, right| left.entry.id.cmp(&right.entry.id));
    found
}

#[test]
fn h305_listing_changes_revision_for_a_gpu_only_edit() {
    let mut recipe = catalogue::shipped()
        .into_iter()
        .find(|recipe| recipe.folder == "immich")
        .expect("shipped Immich");
    let original = listed_one(recipe.clone()).expect("valid recipe");
    for form in &mut recipe.gpu_forms {
        form.compose.push_str("\n# changed GPU file\n");
    }
    let edited = listed_one(recipe).expect("valid after a comment");
    assert_ne!(original.revision, edited.revision);
}
