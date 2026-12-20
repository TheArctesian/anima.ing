use serde_json::Value;

use super::{Fake, crate_folder, entry, patched, shipped};
use crate::{
    Recipe, check,
    entry::MachineTest,
    linuxserver::{Existing, Pin, list, recipe, reviewed, signed_in, tested},
    proposals::{Changed, Options, Outcome, Proposal, change, propose, stale},
    published, read,
};

const TODAY: &str = "2026-12-21";
const FLEET: &str = include_str!("../../../linuxserver/fleet.json");

fn pins() -> String {
    std::fs::read_to_string(crate_folder().join("linuxserver/pins.json")).expect("pins.json")
}

/// The proposal of the next patch version of `id`, and its change.
fn changed(id: &str) -> (Recipe, Proposal, Changed) {
    let recipe = shipped(id);
    let version = entry(&recipe).version;
    let mut registry = Fake::default();
    registry.release(&recipe, &patched(&version));
    let Outcome::Proposed(proposal) = propose(&recipe, &[], &mut registry, Options::default())
    else {
        panic!("{id} has a proposal");
    };
    let changed =
        change(&recipe, &proposal, &pins(), TODAY).expect("the change passes the static test");
    (recipe, proposal, changed)
}

fn text(recipe: &Recipe) -> &str {
    recipe.entry.as_deref().expect("an entry file")
}

/// Ollama, which a person wrote: only the lines of the pin change, and its notes stay.
#[test]
fn h318_a_change_keeps_each_other_byte_of_the_entry_and_adds_one_to_the_revision() {
    let (before, proposal, changed) = changed("ollama");
    let (old, new) = (text(&before), text(&changed.recipe));
    assert_eq!(old.lines().count(), new.lines().count());
    for (line, _) in old.lines().zip(new.lines()).filter(|(old, new)| old != new) {
        let pin_line = [
            "\"version\"",
            "\"revision\"",
            "\"pinned\"",
            "\"image\"",
            "\"tag\"",
            "\"resolved\"",
            "\"platforms\"",
        ]
        .iter()
        .any(|key| line.trim_start().starts_with(key));
        assert!(pin_line, "{line}");
    }
    let (was, now) = (entry(&before), entry(&changed.recipe));
    assert_eq!(
        (now.version.as_str(), now.anima.revision),
        (proposal.to.as_str(), was.anima.revision + 1)
    );
    assert_eq!(now.anima.pinned, TODAY);
    assert_eq!(
        now.anima.version_notes, was.anima.version_notes,
        "the notes are the person's"
    );
    assert_eq!(
        changed.pins, None,
        "an entry that a person wrote has no pin in pins.json"
    );
    let files = std::iter::once(changed.recipe.compose.clone().unwrap_or_default()).chain(
        changed
            .recipe
            .gpu_forms
            .iter()
            .map(|form| form.compose.clone()),
    );
    for file in files {
        assert!(
            was.anima
                .images
                .iter()
                .all(|pinned| !file.contains(&pinned.image))
        );
    }
    assert_eq!(check(&changed.recipe), []);
    assert!(stale(&changed.recipe, &proposal.from).contains(&"compose.yaml:1".to_owned()));
}

/// Radarr, generated from LinuxServer.io: `pins.json` moves with it, and the generator of task
/// H39 makes the same recipe from the new pin, so its byte-for-byte test still passes.
#[test]
fn h318_a_generated_entry_changes_its_pin_and_stays_what_the_generator_makes() {
    let (before, proposal, changed) = changed("radarr");
    let moved = &proposal.images[0];
    let pins: Value = serde_json::from_str(changed.pins.as_deref().expect("a pin")).expect("JSON");
    let digest = moved.image.split_once('@').map_or("", |(_, digest)| digest);
    assert_eq!(pins["radarr"]["tag"], moved.tag.as_str());
    assert_eq!(pins["radarr"]["digest"], digest);
    let old: Value = serde_json::from_str(&self::pins()).expect("JSON");
    for (name, pin) in old.as_object().expect("an object") {
        if name != "radarr" {
            assert_eq!(&pins[name], pin, "{name}");
        }
    }
    let fleet = list(FLEET).expect("the fleet list");
    let image = fleet
        .images
        .iter()
        .find(|image| image.name == "radarr")
        .expect("radarr");
    let pin = Pin {
        tag: moved.tag.clone(),
        digest: digest.to_owned(),
        resolved: TODAY.to_owned(),
        read: fleet.read.clone(),
        platforms: moved.platforms.clone(),
    };
    let others = read(&crate_folder().join("entries")).expect("the entries");
    let taken: Vec<u16> = others
        .iter()
        .filter(|other| other.folder != "radarr")
        .flat_map(published)
        .collect();
    let (kept, test, sign_in) = (reviewed(&before), tested(&before), signed_in(&before));
    assert_eq!(test, Some(MachineTest::NotTested));
    let existing = Existing {
        reviewed: kept.as_ref(),
        tested: test.as_ref(),
        taken: &taken,
        sign_in: sign_in.as_ref(),
        revision: Some(entry(&before).anima.revision + 1),
    };
    assert_eq!(recipe(image, &pin, existing), Ok(changed.recipe));
}
