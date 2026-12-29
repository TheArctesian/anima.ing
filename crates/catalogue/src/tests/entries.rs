//! The tests of single shipped entries and of the members of an entry, beyond the static test
//! that `shipped.rs` runs on each (HOST-047, R-915).

mod addresses;
mod descriptions;
mod immich;
mod karakeep;
mod lifecycle;
mod platforms;
mod searxng;
mod shown;
mod sign_in;
mod version;

use std::path::Path;

use compose_rules::{Checked, Node, Settings};

use crate::{Recipe, entry::Entry, read};

/// The shipped recipe in the folder `folder` of `entries/`.
fn recipe(folder: &str) -> Recipe {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("entries");
    read(&root)
        .expect("the entries folder of the crate is readable")
        .into_iter()
        .find(|recipe| recipe.folder == folder)
        .unwrap_or_else(|| panic!("the recipe {folder} is shipped"))
}

/// The text of one file of a recipe; empty for a file that is not in the folder.
fn text(file: Option<&String>) -> &str {
    file.map_or("", String::as_str)
}

/// The entry file of a recipe.
fn entry(recipe: &Recipe) -> Entry {
    serde_json::from_str(text(recipe.entry.as_ref())).expect("the entry is readable")
}

/// The Compose file of a recipe through the default rules, before and after its example file
/// fills the variables.
fn checked(recipe: &Recipe) -> Checked {
    compose_rules::check(
        text(recipe.compose.as_ref()),
        text(recipe.environment.as_ref()),
        &Settings::default(),
    )
    .expect("the default rules permit the file")
}

/// The services of a Compose file, in the order of the file.
fn services(document: &Node) -> &[(String, Node)] {
    document
        .get("services")
        .and_then(Node::entries)
        .unwrap_or(&[])
}
