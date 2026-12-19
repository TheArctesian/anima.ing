//! The Karakeep recipe (HOST-047, R-915, task H276): the address and the models of a language
//! model that a person gives in the environment file reach Karakeep, each generated secret
//! reaches the services that use it, the addresses that Karakeep reads name the published port
//! and the services of the file, a person can close the signups, and the entry gives no needs
//! and the licence of its upstream project (HOST-058, HOST-059). The static test of each shipped
//! recipe is in `tests/shipped.rs`.

use std::path::Path;

use compose_rules::{Node, Settings};

use crate::{Recipe, entry::Entry, published, read, tests::replaced};

fn karakeep() -> Recipe {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("entries");
    read(&root)
        .expect("the entries folder of the crate is readable")
        .into_iter()
        .find(|recipe| recipe.folder == "karakeep")
        .expect("the Karakeep recipe is shipped")
}

fn text(file: Option<&String>) -> &str {
    file.map_or("", String::as_str)
}

/// The value of `name` in the environment of `service`, after the environment file fills the
/// Compose file.
fn given(recipe: &Recipe, service: &str, name: &str) -> Option<String> {
    let checked = compose_rules::check(
        text(recipe.compose.as_ref()),
        text(recipe.environment.as_ref()),
        &Settings::default(),
    )
    .expect("the rules of a Compose file permit the file");
    let value = checked
        .document
        .get("services")?
        .get(service)?
        .get("environment")?
        .get(name)?;
    value.text().map(str::to_owned)
}

/// The recipe with each `(old, new)` line of its environment file replaced.
fn with_environment(recipe: &Recipe, lines: &[(&str, &str)]) -> Recipe {
    let environment = lines.iter().fold(
        text(recipe.environment.as_ref()).to_owned(),
        |file, (old, new)| replaced(&file, old, new),
    );
    Recipe {
        environment: Some(environment),
        ..recipe.clone()
    }
}

#[test]
fn r_915_a_person_gives_the_address_and_the_models_of_a_language_model() {
    let recipe = karakeep();
    // Karakeep does not start with an empty address, so the shipped file gives one.
    let shipped = given(&recipe, "web", "OPENAI_BASE_URL").unwrap_or_default();
    assert!(shipped.starts_with("https://"), "{shipped}");
    let own = with_environment(
        &recipe,
        &[
            (
                "OPENAI_BASE_URL=https://api.openai.com/v1",
                "OPENAI_BASE_URL=http://models:11434/v1",
            ),
            ("OPENAI_API_KEY=", "OPENAI_API_KEY=ollama"),
            (
                "INFERENCE_TEXT_MODEL=gpt-6-luna",
                "INFERENCE_TEXT_MODEL=gemma3",
            ),
            (
                "INFERENCE_IMAGE_MODEL=gpt-4o-mini",
                "INFERENCE_IMAGE_MODEL=llava",
            ),
        ],
    );
    for (name, value) in [
        ("OPENAI_BASE_URL", "http://models:11434/v1"),
        ("OPENAI_API_KEY", "ollama"),
        ("INFERENCE_TEXT_MODEL", "gemma3"),
        ("INFERENCE_IMAGE_MODEL", "llava"),
    ] {
        assert_eq!(given(&own, "web", name).as_deref(), Some(value), "{name}");
    }
}

#[test]
fn host_047_each_generated_secret_reaches_the_services_that_use_it() {
    let recipe = with_environment(
        &karakeep(),
        &[
            ("NEXTAUTH_SECRET=", "NEXTAUTH_SECRET=5e5510"),
            ("MEILI_MASTER_KEY=", "MEILI_MASTER_KEY=0a1b"),
        ],
    );
    for (service, name, value) in [
        ("web", "NEXTAUTH_SECRET", "5e5510"),
        ("web", "MEILI_MASTER_KEY", "0a1b"),
        ("meilisearch", "MEILI_MASTER_KEY", "0a1b"),
    ] {
        assert_eq!(
            given(&recipe, service, name).as_deref(),
            Some(value),
            "{service} {name}"
        );
    }
}

#[test]
fn host_058_059_karakeep_names_no_needs_and_its_licence_allows_paid_hosting() {
    let recipe = karakeep();
    let entry: Entry = serde_json::from_str(text(recipe.entry.as_ref())).unwrap();
    // The requirements of the upstream installation page name only Docker and Docker Compose.
    assert_eq!(entry.anima.needs, None);
    let hosting = entry.anima.paid_hosting.expect("the licence was read");
    assert_eq!(
        (
            hosting.license.as_str(),
            hosting.allowed,
            hosting.read.as_str()
        ),
        ("AGPL-3.0", true, "2026-12-19")
    );
}

/// The host and the port of an address `scheme://host:port/path`.
fn host_and_port(address: &str) -> (&str, &str) {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let authority = rest.split('/').next().unwrap_or_default();
    authority.rsplit_once(':').unwrap_or((authority, ""))
}

#[test]
fn host_047_the_addresses_of_karakeep_name_its_published_port_and_its_services() {
    let recipe = karakeep();
    let own = given(&recipe, "web", "NEXTAUTH_URL").unwrap_or_default();
    let (_, port) = host_and_port(&own);
    let ports: Vec<String> = published(&recipe).iter().map(u16::to_string).collect();
    assert_eq!(ports, [port], "{own}");
    let document = compose_rules::read_document(text(recipe.compose.as_ref())).unwrap();
    let services: Vec<&str> = document
        .get("services")
        .and_then(Node::entries)
        .unwrap_or_default()
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    for name in ["MEILI_ADDR", "BROWSER_WEB_URL"] {
        let address = given(&recipe, "web", name).unwrap_or_default();
        let (host, _) = host_and_port(&address);
        assert!(services.contains(&host), "{name}: {address}");
    }
}

#[test]
fn host_047_a_person_closes_the_signups_after_the_first_account() {
    let recipe = karakeep();
    // Upstream's default: the first person makes the account of the administrator.
    assert_eq!(
        given(&recipe, "web", "DISABLE_SIGNUPS").as_deref(),
        Some("false")
    );
    let closed = with_environment(
        &recipe,
        &[("DISABLE_SIGNUPS=false", "DISABLE_SIGNUPS=true")],
    );
    assert_eq!(
        given(&closed, "web", "DISABLE_SIGNUPS").as_deref(),
        Some("true")
    );
}
