//! The ARTEX recipe (HOST-053, R-433, task H43): listed only with a digest for each image, with
//! no `build` key, and with the authorised-testing-only notice (OD-HOST-63).

use std::path::Path;

use compose_rules::{Refusal, Rule};

use super::{COMPOSE, codes, replaced, sound};
use crate::{Code, Recipe, read};

const DIGEST: &str =
    "ghcr.io/baarai/artex@sha256:4ff590c3234af26bfcfe0854456c5a99f19d66b81ba3c8853b3282a41f69c436";

fn artex() -> Recipe {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("entries");
    read(&root)
        .expect("the entries folder of the crate is readable")
        .into_iter()
        .find(|recipe| recipe.folder == "artex")
        .expect("the ARTEX recipe is shipped")
}

fn text(file: Option<&String>) -> &str {
    file.map_or("", String::as_str)
}

#[test]
fn host_053_the_artex_entry_names_the_platform_and_its_notice() {
    let recipe = artex();
    let entry = text(recipe.entry.as_ref());
    assert!(entry.contains("penetration-testing platform"));
    assert!(entry.contains("https://github.com/BaaRai/ARTEX"));
    assert!(entry.contains("For authorised testing only"));
    assert!(!text(recipe.compose.as_ref()).contains("build"));
    assert_eq!(codes(&recipe), Vec::new());
}

#[test]
fn r_233_an_artex_image_with_no_digest_is_not_listed() {
    let recipe = artex();
    let tagged = Recipe {
        entry: Some(replaced(
            text(recipe.entry.as_ref()),
            DIGEST,
            "ghcr.io/baarai/artex:0.7.1",
        )),
        compose: Some(replaced(
            text(recipe.compose.as_ref()),
            DIGEST,
            "ghcr.io/baarai/artex:0.7.1",
        )),
        ..recipe
    };
    assert!(codes(&tagged).contains(&Code::ImageNotPinned));
}

#[test]
fn od_host_62_an_artex_build_key_is_refused() {
    let recipe = artex();
    let built = Recipe {
        compose: Some(replaced(
            text(recipe.compose.as_ref()),
            &format!("    image: {DIGEST}\n"),
            &format!("    image: {DIGEST}\n    build: .\n"),
        )),
        ..recipe
    };
    assert!(
        codes(&built)
            .iter()
            .any(|code| matches!(code, Code::ComposeRefused(Refusal::File { rule, .. }) if *rule != Rule::PortNotPermitted)),
        "{:?}",
        codes(&built)
    );
}

#[test]
fn sf_revcatsecret_a_folder_of_keys_is_not_a_secret_but_a_key_is() {
    let with = |line: &str| Recipe {
        compose: Some(replaced(
            COMPOSE,
            "      SECRET: ${NOTES_SECRET}",
            &format!("      SECRET: ${{NOTES_SECRET}}\n      {line}"),
        )),
        ..sound()
    };
    assert_eq!(codes(&with("NOTES_KEY_DIR: /app/keys")), Vec::new());
    for line in ["NOTES_KEY_DIR: hunter2", "NOTES_KEY: /app/keys"] {
        assert_eq!(codes(&with(line)), [Code::SecretInFile], "{line}");
    }
}
