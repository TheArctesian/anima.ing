//! The tests of single shipped entries, beyond the static test that `shipped.rs` runs on each
//! (HOST-047, R-915).

mod immich;
mod karakeep;
mod searxng;

use std::path::Path;

use crate::{Recipe, read};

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
