use std::path::Path;

use compose_rules::{Refusal, Rule};

use crate::{Code, check, read, replacements, shipped};

#[test]
fn host_047_each_shipped_recipe_passes_or_has_its_known_refusal() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("entries");
    let recipes = read(&root).expect("the entries folder of the crate is readable");
    assert!(
        recipes.iter().any(|recipe| recipe.folder == "pihole"),
        "the known-refusal recipe is shipped"
    );
    for recipe in &recipes {
        let codes: Vec<Code> = check(recipe)
            .into_iter()
            .map(|finding| finding.code)
            .collect();
        // Pi-hole serves DNS on port 53, and the rules permit a published port from 1024 only.
        let expected = match recipe.folder.as_str() {
            "pihole" => vec![Code::ComposeRefused(Refusal::File {
                rule: Rule::PortNotPermitted,
                service: Some(0),
            })],
            _ => Vec::new(),
        };
        assert_eq!(codes, expected, "{}", recipe.folder);
    }
    assert_eq!(
        replacements(&recipes),
        [],
        "each replacement is a sound entry"
    );
}

#[test]
fn h38_the_recipes_built_into_the_crate_are_the_recipes_of_the_folder() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("entries");
    let recipes = read(&root).expect("the entries folder of the crate is readable");
    assert_eq!(shipped(), recipes);
}
