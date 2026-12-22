//! The description of each generated entry, which Anima writes (OD-HOST-128): the text of
//! LinuxServer.io is GPL-3.0, so the form reads none of it.

use std::{collections::BTreeMap, sync::LazyLock};

/// One or two sentences for each image, by its name, from what its upstream project is.
static DESCRIPTIONS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("descriptions.json"))
        .expect("descriptions.json is a JSON object of texts")
});

/// The description that Anima wrote for the image `name`, or none.
#[must_use]
pub fn description(name: &str) -> Option<&'static str> {
    DESCRIPTIONS.get(name).map(String::as_str)
}
