//! The needs of an entry and the licence of its upstream project (HOST-058, HOST-059).

use serde_json::{Value as Json, json};

use super::{ENTRY, codes, sound};
use crate::{
    Code, Recipe,
    entry::{Entry, Gpu},
};

fn with_anima(key: &str, value: Json) -> Recipe {
    let mut entry: Json = serde_json::from_str(ENTRY).unwrap();
    entry["anima"][key] = value;
    Recipe {
        entry: Some(entry.to_string()),
        ..sound()
    }
}

fn entry(recipe: &Recipe) -> Entry {
    serde_json::from_str(recipe.entry.as_deref().unwrap()).unwrap()
}

const LICENCE: &str = "2026-12-18";

#[test]
fn host_058_an_entry_lists_with_needs_or_with_none() {
    assert_eq!(
        entry(&sound()).anima.needs,
        None,
        "no needs is unknown needs"
    );
    let gpu = with_anima(
        "needs",
        json!({"memory_mib": 8192, "disk_gib": 20, "gpu": "required", "gpu_memory_mib": 8192}),
    );
    assert_eq!(codes(&gpu), []);
    let needs = entry(&gpu).anima.needs.unwrap();
    assert_eq!((needs.memory_mib, needs.gpu), (8192, Gpu::Required));
    let plain = with_anima("needs", json!({"memory_mib": 2048}));
    assert_eq!(codes(&plain), []);
    let plain = entry(&plain).anima.needs.unwrap();
    assert_eq!((plain.disk_gib, plain.gpu), (None, Gpu::None));
}

#[test]
fn host_058_needs_refuse_a_zero_and_video_memory_with_no_graphics_processor() {
    for needs in [
        json!({"memory_mib": 0, "disk_gib": 2}),
        json!({"memory_mib": 512, "disk_gib": 0}),
        json!({"memory_mib": 512, "disk_gib": 2, "gpu_memory_mib": 4096}),
        json!({"memory_mib": 512, "disk_gib": 2, "gpu": "optional", "gpu_memory_mib": 0}),
    ] {
        assert_eq!(
            codes(&with_anima("needs", needs.clone())),
            [Code::PlacementNotDescribed],
            "{needs}"
        );
    }
    let unknown = with_anima("needs", json!({"memory_mib": 512, "disk_gib": 2, "cpu": 4}));
    assert_eq!(codes(&unknown), [Code::EntryNotReadable]);
    let no_memory = with_anima("needs", json!({"disk_gib": 2}));
    assert_eq!(
        codes(&no_memory),
        [Code::EntryNotReadable],
        "memory is the one value it always names"
    );
}

#[test]
fn host_059_paid_hosting_names_a_licence_and_the_day_of_its_read() {
    let allowed = with_anima(
        "paid_hosting",
        json!({"license": "MIT", "allowed": true, "read": LICENCE}),
    );
    assert_eq!(codes(&allowed), []);
    assert!(entry(&allowed).anima.paid_hosting.unwrap().allowed);
    let empty = with_anima(
        "paid_hosting",
        json!({"license": " ", "allowed": false, "read": LICENCE}),
    );
    assert_eq!(codes(&empty), [Code::PlacementNotDescribed]);
    let note = with_anima(
        "paid_hosting",
        json!({"license": "Open WebUI License", "allowed": true, "note": "", "read": LICENCE}),
    );
    assert_eq!(codes(&note), [Code::PlacementNotDescribed]);
    let day = with_anima(
        "paid_hosting",
        json!({"license": "MIT", "allowed": true, "read": "18 December"}),
    );
    assert_eq!(codes(&day), [Code::DateNotPermitted]);
}

#[test]
fn host_058_059_a_generated_entry_gives_neither() {
    let mut generated: Json = serde_json::from_str(ENTRY).unwrap();
    generated["anima"]["origin"] = json!({"from": "linuxserver", "read": LICENCE});
    generated["anima"]["reviewed"] = json!({"state": "not-reviewed"});
    let listed = Recipe {
        entry: Some(generated.to_string()),
        ..sound()
    };
    assert_eq!(codes(&listed), []);
    generated["anima"]["needs"] = json!({"memory_mib": 512, "disk_gib": 2});
    let with_needs = Recipe {
        entry: Some(generated.to_string()),
        ..sound()
    };
    assert_eq!(codes(&with_needs), [Code::PlacementNotDescribed]);
}
