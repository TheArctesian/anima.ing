//! The entry of `SearXNG` (HOST-047, R-915, task H277): the Compose file of the upstream project with
//! each image by a digest, the settings of the recipe that answer in JSON, its secret key made at
//! the install, no needs that its documentation does not name (HOST-058), and the paid hosting of
//! its licence file (HOST-059).

use std::path::Path;

use compose_rules::{Checked, Node, Settings};

use crate::{
    Code, Recipe,
    entry::{Entry, PaidHosting, Reach},
    published, read,
    tests::{codes, replaced},
};

const SEARXNG: &str = "docker.io/searxng/searxng@sha256:fef6fc765bbf465797b1aa22373b0f034ed2b92943f39ded6d91ab6a7704b84d";
const VALKEY: &str = "docker.io/valkey/valkey@sha256:ae04a5023e8dcdcf6aee74542ca38e1e55769bad888e7b2fb99c232b6a63b21a";
const VERSION: &str = "2026.12.19-d32e8c0b9";
const READ: &str = "2026-12-19";

fn searxng() -> Recipe {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("entries");
    read(&root)
        .expect("the entries folder of the crate is readable")
        .into_iter()
        .find(|recipe| recipe.folder == "searxng")
        .expect("the SearXNG recipe is shipped")
}

fn text(file: Option<&String>) -> &str {
    file.map_or("", String::as_str)
}

fn entry(recipe: &Recipe) -> Entry {
    serde_json::from_str(text(recipe.entry.as_ref())).expect("the entry is readable")
}

fn checked(recipe: &Recipe) -> Checked {
    compose_rules::check(
        text(recipe.compose.as_ref()),
        text(recipe.environment.as_ref()),
        &Settings::default(),
    )
    .expect("the default rules permit the file")
}

fn services(document: &Node) -> &[(String, Node)] {
    document
        .get("services")
        .and_then(Node::entries)
        .unwrap_or(&[])
}

fn service<'a>(document: &'a Node, name: &str) -> Option<&'a Node> {
    services(document)
        .iter()
        .find(|(found, _)| found == name)
        .map(|(_, node)| node)
}

fn variable<'a>(document: &'a Node, service_name: &str, name: &str) -> Option<&'a str> {
    service(document, service_name)
        .and_then(|node| node.get("environment"))
        .and_then(|environment| environment.get(name))
        .and_then(Node::text)
}

fn texts(node: Option<&Node>) -> Vec<&str> {
    match node {
        Some(Node::List(items)) => items.iter().filter_map(Node::text).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn host_047_the_searxng_entry_passes_the_static_test() {
    let recipe = searxng();
    assert_eq!(codes(&recipe), []);
    let entry = entry(&recipe);
    assert_eq!(
        (
            entry.name.as_str(),
            entry.version.as_str(),
            entry.documentation_url.as_str()
        ),
        (
            "SearXNG",
            VERSION,
            "https://docs.searxng.org/admin/installation-docker.html"
        )
    );
}

#[test]
fn r_233_each_searxng_image_is_named_by_its_pinned_digest() {
    let recipe = searxng();
    let entry = entry(&recipe);
    let images: Vec<(&str, &str, &str, &str)> = entry
        .anima
        .images
        .iter()
        .map(|pinned| {
            (
                pinned.service.as_str(),
                pinned.image.as_str(),
                pinned.tag.as_str(),
                pinned.resolved.as_str(),
            )
        })
        .collect();
    assert_eq!(
        images,
        [
            ("core", SEARXNG, VERSION, READ),
            ("valkey", VALKEY, "9.2.2-alpine", READ)
        ]
    );
    let latest = "docker.io/searxng/searxng:latest";
    let tagged = Recipe {
        entry: Some(replaced(text(recipe.entry.as_ref()), SEARXNG, latest)),
        compose: Some(replaced(text(recipe.compose.as_ref()), SEARXNG, latest)),
        ..recipe
    };
    assert!(codes(&tagged).contains(&Code::ImageNotPinned));
}

#[test]
fn host_047_searxng_reaches_its_own_valkey_and_has_no_proxy() {
    let document = checked(&searxng()).document;
    let names: Vec<&str> = services(&document)
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(names, ["core", "valkey"]);
    assert_eq!(
        variable(&document, "core", "SEARXNG_VALKEY_URL"),
        Some("valkey://valkey:6379/0")
    );
}

#[test]
fn host_047_searxng_reads_the_settings_of_the_recipe_in_place_of_its_own() {
    let document = checked(&searxng()).document;
    let mounts: Vec<(Option<&str>, Option<&str>)> =
        match service(&document, "core").and_then(|core| core.get("configs")) {
            Some(Node::List(mounts)) => mounts
                .iter()
                .map(|mount| {
                    (
                        mount.get("source").and_then(Node::text),
                        mount.get("target").and_then(Node::text),
                    )
                })
                .collect(),
            _ => Vec::new(),
        };
    assert_eq!(
        mounts,
        [(Some("settings"), Some("/etc/searxng/settings.yml"))]
    );
}

#[test]
fn r_915_the_settings_of_searxng_answer_in_json_and_keep_the_upstream_defaults() {
    let document = checked(&searxng()).document;
    let content = document
        .get("configs")
        .and_then(|configs| configs.get("settings"))
        .and_then(|settings| settings.get("content"))
        .and_then(Node::text)
        .expect("the recipe writes settings.yml");
    let settings = compose_rules::read_document(content).expect("settings.yml is YAML");
    assert_eq!(
        settings.get("use_default_settings").and_then(Node::text),
        Some("true")
    );
    assert_eq!(
        texts(
            settings
                .get("search")
                .and_then(|search| search.get("formats"))
        ),
        ["html", "json"]
    );
    assert_eq!(
        settings
            .get("server")
            .and_then(|server| server.get("image_proxy"))
            .and_then(Node::text),
        Some("true")
    );
}

#[test]
fn host_002_each_searxng_service_stays_stopped_when_docker_restarts() {
    let document = checked(&searxng()).document;
    let policies: Vec<(&str, Option<&str>)> = services(&document)
        .iter()
        .map(|(name, service)| (name.as_str(), service.get("restart").and_then(Node::text)))
        .collect();
    assert_eq!(
        policies,
        [
            ("core", Some("unless-stopped")),
            ("valkey", Some("unless-stopped"))
        ]
    );
}

#[test]
fn sf_225_the_secret_key_of_searxng_is_made_at_the_install() {
    let recipe = searxng();
    assert_eq!(entry(&recipe).anima.generated, ["SEARXNG_SECRET"]);
    assert!(
        text(recipe.environment.as_ref()).contains("# generated at install\nSEARXNG_SECRET=\n")
    );
    let unfilled = checked(&recipe).unfilled;
    assert_eq!(
        variable(&unfilled, "core", "SEARXNG_SECRET"),
        Some("${SEARXNG_SECRET}")
    );
}

#[test]
fn host_047_searxng_publishes_its_web_port_on_the_machine_and_its_test_reaches_it() {
    let recipe = searxng();
    assert_eq!(published(&recipe), [8888]);
    let test = entry(&recipe).anima.test;
    assert_eq!(
        (
            test.service.as_str(),
            test.port,
            test.reach,
            test.path.as_deref(),
            test.statuses.as_slice(),
            test.limit_seconds
        ),
        ("core", 8080, Reach::Http, Some("/"), &[200][..], 300)
    );
}

#[test]
fn host_042_each_searxng_volume_has_its_kind_of_copy() {
    let entry = entry(&searxng());
    let volumes: Vec<(&str, crate::entry::Copy)> = entry
        .anima
        .volumes
        .iter()
        .map(|kept| (kept.volume.as_str(), kept.copy))
        .collect();
    assert_eq!(
        volumes,
        [
            ("core-config", crate::entry::Copy::Files),
            ("core-data", crate::entry::Copy::Sqlite),
            ("valkey-data", crate::entry::Copy::Cache)
        ]
    );
}

#[test]
fn host_058_searxng_has_no_needs_because_its_documentation_names_none() {
    assert_eq!(entry(&searxng()).anima.needs, None);
}

#[test]
fn host_059_the_agpl_of_searxng_allows_paid_hosting() {
    assert_eq!(
        entry(&searxng()).anima.paid_hosting,
        Some(PaidHosting {
            license: "AGPL-3.0".to_owned(),
            allowed: true,
            note: Some(
                "A changed program offers its source to its users (section 13 of the licence)."
                    .to_owned()
            ),
            read: READ.to_owned(),
        })
    );
}
