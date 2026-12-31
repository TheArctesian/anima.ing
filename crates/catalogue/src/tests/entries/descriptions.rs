//! No entry carries the words or an icon of LinuxServer.io, whose text is GPL-3.0 (OD-HOST-128,
//! R-918, task H332): the generated entries take facts only, and Anima writes their descriptions.

use std::path::Path;

use super::entry;
use crate::{
    linuxserver::{Existing, description, list, recipe},
    read,
    tests::{
        linuxserver::{FLEET, pin},
        replaced,
    },
};

/// The name and the hosts of LinuxServer.io. The image `lscr.io/linuxserver/...` is a fact of
/// `anima.images` and `compose.yaml`, which this test does not read.
const PUBLISHER: [&str; 2] = ["linuxserver", "lscr.io"];

#[test]
fn h332_no_description_or_icon_of_an_entry_names_linuxserver() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("entries");
    let recipes = read(&root).expect("the entries folder of the crate is readable");
    for recipe in &recipes {
        let entry = entry(recipe);
        let shown = [entry.description, entry.icon_url.unwrap_or_default()];
        for text in shown.map(|text| text.to_lowercase()) {
            for name in PUBLISHER {
                assert!(!text.contains(name), "{}: {text}", recipe.folder);
            }
        }
    }
}

#[test]
fn h332_the_form_writes_the_description_of_anima_and_no_text_or_icon_of_the_publisher() {
    let publisher = r#""name": "radarr",
          "description": "Words of the publisher.",
          "project_logo": "https://raw.githubusercontent.com/linuxserver/docker-templates/master/radarr.png","#;
    let fleet = replaced(FLEET, r#""name": "radarr","#, publisher);
    let images = list(&fleet).expect("the fleet list is readable").images;
    let image = (images.iter().find(|image| image.name == "radarr")).expect("the image is listed");
    let made = recipe(image, &pin("radarr"), Existing::default()).expect("the image fits");
    let entry = entry(&made);
    let written = description("radarr").expect("Anima describes radarr");
    assert_eq!(
        (entry.description.as_str(), entry.icon_url),
        (written, None)
    );
}
