//! The Immich recipe (HOST-047, R-915, task H275): the server reaches the other services of the
//! file and signs in to its database, each volume has the copy that its data needs, and the needs
//! and the licence come from the upstream project (HOST-058, HOST-059).

use std::path::Path;

use compose_rules::{Node, Settings};

use crate::{
    Recipe,
    entry::{self, Entry, Gpu, Needs, PaidHosting},
    privileges::environment,
    read,
};

/// Each address that the server reads, with the host that it uses when no variable gives one.
/// `docs/install/environment-variables.md` of the release gives the first two; the release file
/// names no address of machine learning, so the server finds it by the name of its service.
const REACHED: [(&str, &str); 3] = [
    ("DB_HOSTNAME", "database"),
    ("REDIS_HOSTNAME", "redis"),
    (
        "IMMICH_CONFIG_MACHINE_LEARNING_URLS",
        "immich-machine-learning",
    ),
];

fn immich() -> Recipe {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("entries");
    read(&root)
        .expect("the entries folder of the crate is readable")
        .into_iter()
        .find(|recipe| recipe.folder == "immich")
        .expect("the Immich recipe is shipped")
}

fn entry(recipe: &Recipe) -> Entry {
    serde_json::from_str(recipe.entry.as_deref().unwrap_or_default())
        .expect("the entry is readable")
}

/// The Compose file as its author wrote it, before the example file fills its variables.
fn written(recipe: &Recipe) -> Node {
    compose_rules::check(
        recipe.compose.as_deref().unwrap_or_default(),
        recipe.environment.as_deref().unwrap_or_default(),
        &Settings::default(),
    )
    .expect("the default rules permit the file")
    .unfilled
}

fn services(document: &Node) -> &[(String, Node)] {
    document
        .get("services")
        .and_then(Node::entries)
        .unwrap_or(&[])
}

fn variable<'a>(document: &'a Node, service: &str, name: &str) -> Option<&'a str> {
    let (_, found) = services(document)
        .iter()
        .find(|(each, _)| each == service)?;
    environment(found)
        .into_iter()
        .find(|(each, _)| *each == name)
        .map(|(_, value)| value)
}

/// The volume that `service` mounts at `target`.
fn mounted<'a>(document: &'a Node, service: &str, target: &str) -> Option<&'a str> {
    let (_, found) = services(document)
        .iter()
        .find(|(each, _)| each == service)?;
    let Some(Node::List(mounts)) = found.get("volumes") else {
        return None;
    };
    mounts
        .iter()
        .find(|mount| mount.get("target").and_then(Node::text) == Some(target))
        .and_then(|mount| mount.get("source"))
        .and_then(Node::text)
}

#[test]
fn host_047_the_immich_server_reaches_each_service_that_it_uses_by_name() {
    let document = written(&immich());
    let names: Vec<&str> = services(&document)
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    for (address, default) in REACHED {
        let given = variable(&document, "immich-server", address).unwrap_or(default);
        let host = given
            .trim_start_matches("http://")
            .split([':', '/'])
            .next()
            .unwrap_or_default();
        assert!(names.contains(&host), "{address} reaches {host}: {names:?}");
    }
}

#[test]
fn host_047_the_immich_server_signs_in_with_the_values_that_made_its_database() {
    let document = written(&immich());
    for (server, database) in [
        ("DB_USERNAME", "POSTGRES_USER"),
        ("DB_PASSWORD", "POSTGRES_PASSWORD"),
        ("DB_DATABASE_NAME", "POSTGRES_DB"),
    ] {
        let given = variable(&document, "immich-server", server);
        assert!(given.is_some(), "{server}");
        assert_eq!(given, variable(&document, "database", database), "{server}");
    }
}

#[test]
fn host_042_immich_copies_its_photos_and_its_database_and_downloads_its_models_again() {
    let recipe = immich();
    let document = written(&recipe);
    let volumes = entry(&recipe).anima.volumes;
    // The cache of the server holds data that must persist (the Docker Compose page of the
    // documentation); the models of machine learning download again.
    for (service, target, copy) in [
        ("immich-server", "/data", entry::Copy::Files),
        ("immich-server", "/cache", entry::Copy::Files),
        (
            "database",
            "/var/lib/postgresql/data",
            entry::Copy::Postgresql,
        ),
        ("immich-machine-learning", "/cache", entry::Copy::Cache),
    ] {
        let volume = mounted(&document, service, target);
        let kept = volumes
            .iter()
            .find(|kept| Some(kept.volume.as_str()) == volume)
            .map(|kept| kept.copy);
        assert_eq!(kept, Some(copy), "{service} {target}");
    }
}

#[test]
fn host_058_059_immich_is_placed_by_its_requirements_page_and_its_licence() {
    let anima = entry(&immich()).anima;
    // "RAM: Minimum 6GB" (`docs/install/requirements.md` of the release v4.0.0). The page names
    // no free disk and no graphics processor, and the image of machine learning is the image
    // for the processor.
    assert_eq!(
        anima.needs,
        Some(Needs {
            memory_mib: 6 * 1024,
            disk_gib: None,
            gpu: Gpu::None,
            gpu_memory_mib: None,
        })
    );
    // The licence file of the release is the GNU Affero General Public License 3.0, with no
    // additional terms.
    assert_eq!(
        anima.paid_hosting,
        Some(PaidHosting {
            license: "AGPL-3.0".to_owned(),
            allowed: true,
            note: Some(
                "A changed program offers its source to its users (section 13 of the licence)."
                    .to_owned()
            ),
            read: "2026-12-19".to_owned(),
        })
    );
}
