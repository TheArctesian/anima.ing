use compose_rules::{Settings, check};
use serde_json::{Value as Json, json};

use super::{COMPOSE, ENTRY, ENVIRONMENT};
use crate::{
    Code, Recipe,
    entry::Entry,
    overrides::{Change, Refusal, Value, compile},
};

const EXAMPLE_ENVIRONMENT: &str = "NOTES_DEBUG=false\nNOTES_LIMIT=10\nNOTES_THEME=light\n";
const COMPOSE_ENVIRONMENT: &str = r"      DEBUG: ${NOTES_DEBUG}
      LIMIT: ${NOTES_LIMIT}
      THEME: ${NOTES_THEME}";

fn recipe() -> Recipe {
    let mut entry: Json = serde_json::from_str(ENTRY).unwrap();
    entry["anima"]["volumes"] = json!([]);
    entry["anima"]["override_slots"] = json!([
        {
            "id": "port", "label": "Local port", "field": {
                "kind": "published-port", "service": "notes",
                "target": 8080, "default": 8080, "minimum": 8000, "maximum": 42000
            }
        },
        {
            "id": "debug", "label": "Debug details", "field": {
                "kind": "environment-boolean", "default": false,
                "binding": {"service": "notes", "key": "DEBUG", "variable": "NOTES_DEBUG"}
            }
        },
        {
            "id": "limit", "label": "Display limit", "field": {
                "kind": "environment-integer", "default": 10, "minimum": 1, "maximum": 20,
                "binding": {"service": "notes", "key": "LIMIT", "variable": "NOTES_LIMIT"}
            }
        },
        {
            "id": "theme", "label": "Theme", "field": {
                "kind": "environment-choice", "default": "light",
                "binding": {"service": "notes", "key": "THEME", "variable": "NOTES_THEME"},
                "choices": [
                    {"id": "light", "label": "Light", "encoded": "light"},
                    {"id": "dark", "label": "Dark", "encoded": "dark"}
                ]
            }
        }
    ]);
    let (compose, _) = COMPOSE.split_once("    volumes:").unwrap();
    Recipe {
        folder: "notes".to_owned(),
        entry: Some(entry.to_string()),
        compose: Some(compose.replace(
            "      SECRET: ${NOTES_SECRET}",
            &format!("      SECRET: ${{NOTES_SECRET}}\n{COMPOSE_ENVIRONMENT}"),
        )),
        environment: Some(format!("{ENVIRONMENT}{EXAMPLE_ENVIRONMENT}")),
        gpu_forms: Vec::new(),
    }
}

fn parts(recipe: &Recipe) -> (Entry, &str, &str) {
    (
        serde_json::from_str(recipe.entry.as_deref().unwrap()).unwrap(),
        recipe.compose.as_deref().unwrap(),
        recipe.environment.as_deref().unwrap(),
    )
}

fn change(slot: &str, value: Value) -> Change {
    Change {
        slot: slot.to_owned(),
        value,
    }
}

#[test]
fn h75_compiler_round_trips_exact_port_and_closed_environment_settings() {
    let recipe = recipe();
    assert!(
        crate::check(&recipe).is_empty(),
        "{:?}",
        crate::check(&recipe)
    );
    let (entry, compose, environment) = parts(&recipe);
    let input = [
        change("theme", Value::EnvironmentChoice("dark".to_owned())),
        change("port", Value::PublishedPort(41001)),
        change("limit", Value::EnvironmentInteger(20)),
        change("debug", Value::EnvironmentBoolean(true)),
    ];
    let result = compile(&entry.anima, compose, environment, &input).unwrap();
    let ordered: Vec<_> = result
        .changes
        .iter()
        .map(|change| change.slot.as_str())
        .collect();
    assert_eq!(ordered, ["debug", "limit", "port", "theme"]);
    assert_eq!(result.changes, result.effective);
    assert_eq!(result.ports.len(), 1);
    assert_eq!(
        (result.ports[0].target, result.ports[0].published),
        (8080, 41001)
    );
    assert_eq!(entry.anima.test.port, 8080);
    assert_eq!(
        result.environment,
        format!("{ENVIRONMENT}NOTES_DEBUG=true\nNOTES_LIMIT=20\nNOTES_THEME=dark\n")
    );
    let expected_compose = compose.replace("published: 8080", "published: 41001");
    let expected = check(&expected_compose, &result.environment, &Settings::default()).unwrap();
    let output = check(&result.compose, &result.environment, &Settings::default()).unwrap();
    assert_eq!(expected.document, output.document);
    assert_eq!(expected.unfilled, output.unfilled);
    assert!(
        !serde_json::to_string(&result.effective)
            .unwrap()
            .contains("NOTES_SECRET")
    );
}

#[test]
fn h75_compiler_refuses_wrong_types_defaults_duplicates_and_reserved_ports() {
    let recipe = recipe();
    let (entry, compose, environment) = parts(&recipe);
    for inputs in [
        vec![],
        vec![change("port", Value::PublishedPort(8080))],
        vec![change("port", Value::PublishedPort(8443))],
        vec![change("port", Value::PublishedPort(41641))],
        vec![change("port", Value::PublishedPort(7000))],
        vec![change("port", Value::EnvironmentInteger(41000))],
        vec![change("absent", Value::EnvironmentBoolean(true))],
        vec![change(
            "theme",
            Value::EnvironmentChoice("dark\nSECRET=overwrite".to_owned()),
        )],
        vec![change("limit", Value::EnvironmentInteger(21))],
        vec![
            change("port", Value::PublishedPort(41000)),
            change("port", Value::PublishedPort(41001)),
        ],
    ] {
        assert!(matches!(
            compile(&entry.anima, compose, environment, &inputs),
            Err(Refusal::InvalidChanges)
        ));
    }
}

#[test]
fn h75_compiler_refuses_volume_paths_and_extra_template_references() {
    let recipe = recipe();
    let (entry, compose, environment) = parts(&recipe);
    let input = [change("debug", Value::EnvironmentBoolean(true))];
    let storage = format!("{compose}volumes:\n  notes:\n");
    assert!(matches!(
        compile(&entry.anima, &storage, environment, &input),
        Err(Refusal::UnsupportedRecipe)
    ));
    let duplicate = compose.replace(
        "      DEBUG:",
        "      ANOTHER: ${NOTES_DEBUG:-false}\n      DEBUG:",
    );
    assert!(matches!(
        compile(&entry.anima, &duplicate, environment, &input),
        Err(Refusal::UnreviewedRecipe)
    ));
    let invalid = Recipe {
        compose: Some(duplicate),
        ..recipe
    };
    assert!(super::codes(&invalid).contains(&Code::OverrideManifestNotPermitted));
}
