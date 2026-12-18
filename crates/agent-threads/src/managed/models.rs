//! Managed inventory carries only launchable identifiers. Never forward endpoint
//! URLs, account metadata, program diagnostics, descriptions or tool output.
use crate::{
    control::{ModelRow, Outcome},
    drive::{Model, ModelChoice, Program},
};
use daemon_core::wire::SessionReference;

fn choice(id: &str) -> Option<ModelChoice> {
    (SessionReference::valid_local_model(id) || Model::try_from(id.to_owned()).is_ok()).then(|| {
        ModelChoice {
            value: id.to_owned(),
            ..Default::default()
        }
    })
}

#[must_use]
pub fn inventory(known: &[ModelRow], local: &[serde_json::Value]) -> Outcome {
    let mut models = Vec::new();
    for program in [Program::Codex, Program::ClaudeCode] {
        let mut items = Vec::new();
        let ids = local
            .iter()
            .filter_map(|row| row["id"].as_str())
            .filter(|id| SessionReference::valid_local_model(id));
        let provider = known
            .iter()
            .filter(|row| row.program == program)
            .flat_map(|row| &row.models)
            .map(|model| model.value.as_str());
        for model in ids.chain(provider).filter_map(choice) {
            if !items.contains(&model) {
                items.push(model);
            }
            if items.len() == 48 {
                break;
            }
        }
        models.push(ModelRow {
            program,
            models: items,
            at: chrono::Utc::now(),
        });
    }
    Outcome::Models {
        models,
        programs: Vec::new(),
    }
}

pub(super) fn valid(rows: &[ModelRow]) -> bool {
    rows.len() == 2
        && rows[0].program == Program::Codex
        && rows[1].program == Program::ClaudeCode
        && rows.iter().all(|row| {
            row.models.len() <= 48
                && row
                    .models
                    .iter()
                    .all(|model| choice(&model.value).as_ref() == Some(model))
        })
}

#[test]
fn managed_inventory_has_no_paths_addresses_or_free_text() {
    let local = serde_json::json!([{"id":"@ollama/demo:7b","path":"/private"},
        {"id":"@ollama/demo:7b"},{"id":"http://localhost"},{"id":"@local/other"}]);
    let Outcome::Models { mut models, .. } = inventory(&[], local.as_array().unwrap()) else {
        unreachable!()
    };
    assert!(valid(&models));
    assert_eq!(models[0].models.len(), 1);
    models[0].models[0].name = "private".to_owned();
    assert!(!valid(&models));
}
