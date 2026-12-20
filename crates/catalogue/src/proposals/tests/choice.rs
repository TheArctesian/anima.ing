use serde_json::json;

use super::{Fake, bumped, digest, edited, entry, shipped};
use crate::{
    file::bare,
    proposals::{Hold, Options, Outcome, Proposal, Skip, propose},
};

const MAJOR: Options = Options { major: true };

fn proposed(outcome: Outcome) -> Proposal {
    match outcome {
        Outcome::Proposed(proposal) => proposal,
        other => panic!("no proposal: {other:?}"),
    }
}

/// Ollama, whose version is `0.x`: a newer minor version is a newer major version.
#[test]
fn h318_the_proposal_stays_in_the_major_version_unless_asked() {
    let recipe = shipped("ollama");
    let version = entry(&recipe).version;
    let (patch, minor) = (bumped(&version, 2), bumped(&version, 1));
    let mut registry = Fake::default();
    for release in [&patch, &minor] {
        registry.release(&recipe, release);
    }
    registry.add("ollama/ollama", "latest");
    let within = proposed(propose(&recipe, &[], &mut registry, Options::default()));
    assert_eq!((within.to.as_str(), within.major), (patch.as_str(), false));
    let across = proposed(propose(&recipe, &[], &mut registry, MAJOR));
    assert_eq!((across.to.as_str(), across.major), (minor.as_str(), true));
    let mut only_major = Fake::default();
    only_major.release(&recipe, &minor);
    let current = propose(&recipe, &[], &mut only_major, Options::default());
    assert_eq!(
        current,
        Outcome::Current {
            newer_major: Some(minor)
        }
    );
}

#[test]
fn h318_a_pre_release_is_never_proposed() {
    let recipe = shipped("ollama");
    let version = entry(&recipe).version;
    let patch = bumped(&version, 2);
    let mut registry = Fake::default();
    registry.release(&recipe, &format!("{}-rc1", bumped(&patch, 2)));
    registry.release(&recipe, &patch);
    registry.release(&recipe, &format!("{}-beta", bumped(&version, 0)));
    let chosen = proposed(propose(&recipe, &[], &mut registry, MAJOR));
    assert_eq!(chosen.to, patch);
    let beta = edited(&recipe, |value| {
        value["version"] = json!(format!("{version}-beta.1"));
        value["anima"]["images"][0]["tag"] = json!(format!("{version}-beta.1"));
    });
    let outcome = propose(&beta, &[], &mut registry, Options::default());
    assert_eq!(
        outcome,
        Outcome::Skipped(Skip::PreRelease),
        "a pinned pre-release"
    );
}

/// Immich: its server and each image of its machine learning, the GPU forms with their own tags,
/// move; its Valkey and its PostgreSQL do not.
#[test]
fn h318_each_image_that_names_the_version_moves_and_a_bundled_database_never() {
    let recipe = shipped("immich");
    let old = entry(&recipe);
    let next = bumped(bare(&old.version), 1);
    let mut registry = Fake::default();
    registry.release(&recipe, &next);
    let proposal = proposed(propose(&recipe, &[], &mut registry, Options::default()));
    for moved in &proposal.images {
        let pinned = &old.anima.images[moved.index];
        assert_eq!(moved.tag, pinned.tag.replace(bare(&old.version), &next));
        let repository = pinned
            .image
            .split_once('@')
            .map_or("", |(repository, _)| repository);
        assert_eq!(
            moved.image,
            format!("{repository}@{}", digest(repository, &moved.tag))
        );
        assert_eq!(
            moved.platforms,
            ["linux/amd64", "linux/arm64"],
            "sorted, once, no attestation"
        );
    }
    let services: Vec<&str> = proposal
        .images
        .iter()
        .map(|moved| moved.service.as_str())
        .collect();
    assert_eq!(
        services,
        [
            "immich-server",
            "immich-machine-learning",
            "immich-machine-learning",
            "immich-machine-learning"
        ]
    );
    let named = edited(&recipe, |value| {
        let images = value["anima"]["images"].as_array_mut().expect("images");
        let database = images
            .iter_mut()
            .find(|image| image["service"] == "database")
            .expect("a database");
        database["tag"] = json!(old.version.clone());
    });
    let proposal = proposed(propose(&named, &[], &mut registry, Options::default()));
    assert!(
        proposal
            .images
            .iter()
            .all(|moved| moved.service != "database"),
        "a database never moves by itself"
    );
}

#[test]
fn h318_an_image_whose_new_tag_is_not_there_stops_the_proposal_of_its_entry() {
    let recipe = shipped("ollama");
    let version = entry(&recipe).version;
    let patch = bumped(&version, 2);
    let mut registry = Fake::with(&[("ollama/ollama", &version), ("ollama/ollama", &patch)]);
    let outcome = propose(&recipe, &[], &mut registry, Options::default());
    let tag = format!("{patch}-rocm");
    assert_eq!(
        outcome,
        Outcome::Skipped(Skip::TagMissing {
            service: "ollama".to_owned(),
            tag
        })
    );
}

#[test]
fn h318_a_held_or_deprecated_entry_is_never_proposed_and_its_registry_not_read() {
    let recipe = shipped("ollama");
    let version = entry(&recipe).version;
    let mut registry = Fake::default();
    registry.release(&recipe, &bumped(&version, 2));
    let hold = Hold {
        entry: "ollama".to_owned(),
        version,
        reason: "The next release changes the folder of the models.".to_owned(),
    };
    let outcome = propose(&recipe, std::slice::from_ref(&hold), &mut registry, MAJOR);
    assert_eq!(outcome, Outcome::Held(hold));
    let deprecated = edited(&recipe, |value| {
        value["anima"]["deprecated"] = json!({ "note": "Replaced." });
    });
    assert_eq!(
        propose(&deprecated, &[], &mut registry, MAJOR),
        Outcome::Deprecated
    );
    assert!(registry.listed.is_empty() && registry.reads.is_empty());
}

#[test]
fn h318_a_tag_with_no_number_is_not_followed() {
    let recipe = edited(&shipped("ollama"), |value| {
        value["version"] = json!("latest");
        value["anima"]["images"][0]["tag"] = json!("latest");
    });
    let mut registry = Fake::with(&[("ollama/ollama", "latest"), ("ollama/ollama", "1.0.0")]);
    let outcome = propose(&recipe, &[], &mut registry, MAJOR);
    assert_eq!(outcome, Outcome::Skipped(Skip::MovingTag));
}

/// LinuxServer.io started the build numbers of Sonarr again: `-ls329` was built before `-ls1`.
#[test]
fn h318_a_tag_whose_image_is_older_than_the_pinned_one_is_never_proposed() {
    let pinned = "7.0.3.10918-ls5";
    let recipe = edited(&shipped("radarr"), |value| {
        value["version"] = json!(pinned);
        value["anima"]["images"][0]["tag"] = json!(pinned);
    });
    let image = entry(&recipe).anima.images[0].image.clone();
    let (repository, digest) = image.split_once('@').expect("a pinned image");
    let mut registry = Fake::default();
    registry.built_at(repository, digest, "2026-12-10");
    for (build, day) in [("ls328", "2026-11-20"), ("ls329", "2026-11-27")] {
        registry.add(repository, &format!("7.0.3.10918-{build}"));
        registry.built_at(repository, &format!("7.0.3.10918-{build}"), day);
    }
    let older = propose(&recipe, &[], &mut registry, Options::default());
    let tag = "7.0.3.10918-ls329".to_owned();
    assert_eq!(older, Outcome::Skipped(Skip::Older { tag }));
    registry.add(repository, "7.0.3.10918-ls6");
    registry.built_at(repository, "7.0.3.10918-ls6", "2026-12-17");
    let chosen = proposed(propose(&recipe, &[], &mut registry, Options::default()));
    assert_eq!(chosen.to, "7.0.3.10918-ls6");
}

/// Searxng publishes several tags a day that differ only by the commit.
#[test]
fn h318_of_tags_that_differ_only_by_a_commit_the_one_built_last_is_proposed() {
    let pinned = "2026.12.19-d32e8c0b9";
    let recipe = edited(&shipped("radarr"), |value| {
        value["version"] = json!(pinned);
        value["anima"]["images"][0]["tag"] = json!(pinned);
    });
    let image = entry(&recipe).anima.images[0].image.clone();
    let repository = image
        .split_once('@')
        .map_or("", |(repository, _)| repository);
    let mut registry = Fake::default();
    for (tag, day) in [
        ("2026.12.20-a2522c85b", "2026-12-20"),
        ("2026.12.20-7338ddb46", "2026-12-21"),
        ("2026.12.20-0b1c2d3e4", "2026-12-19"),
    ] {
        registry.add(repository, tag);
        registry.built_at(repository, tag, day);
    }
    let chosen = proposed(propose(&recipe, &[], &mut registry, Options::default()));
    assert_eq!(chosen.to, "2026.12.20-7338ddb46");
}
