//! Grok, measured with Grok 1.0.92 (TH119).

use crate::{
    drive::{DriveEvent, Effort, EffortWords, Mode, Model, ModelChoice},
    held,
};
use serde_json::{Value, json};

use super::{AcpAgent, ModeCall, asks_for_sign_in, no_variables};

pub static GROK: AcpAgent = AcpAgent {
    name: "Grok",
    key: "grok",
    args: &["agent", "--no-leader", "stdio"],
    mode,
    hooks: None,
    takes: |_| true,
    sets: no_variables,
    asks_in: None,
    lead: None,
    signed_out: asks_for_sign_in,
    signs_in: None,
    model_option: "model",
    effort_option: "reasoning_effort",
    models,
    late_input: false,
    models_in_session: false,
    fixed: "Start a new Grok thread to change permissions; choose Grok Fast as a model.",
    compacts: "Grok compacts with /compact: send it as a prompt.",
};

/// Full access sets `yoloMode`; Ask clears it. Each clears `autoMode`, so a setting of the
/// person never lets Grok decide.
fn mode(mode: Mode) -> Option<ModeCall> {
    let yolo = match mode {
        Mode::FullAccess => true,
        Mode::Ask => false,
        Mode::AcceptEdits | Mode::Plan => return None,
    };
    Some(ModeCall::Meta(json!({"yoloMode":yolo,"autoMode":false})))
}

/// Reads only model metadata; account and authentication fields never leave the adapter.
fn models(initialized: &Value) -> Option<DriveEvent> {
    let state = &initialized["_meta"]["modelState"];
    let rows = state.get("availableModels")?.as_array()?;
    let models = rows
        .iter()
        .take(200)
        .filter_map(|row| {
            let value = row["modelId"].as_str()?;
            Model::new(value).ok()?;
            let meta = &row["_meta"];
            let efforts: Vec<String> = meta["reasoningEfforts"]
                .as_array()
                .into_iter()
                .flatten()
                .take(32)
                .filter_map(|effort| effort["id"].as_str())
                .filter(|effort| serde_json::from_value::<Effort>(Value::from(*effort)).is_ok())
                .map(str::to_owned)
                .collect();
            let default_effort = meta["reasoningEffort"]
                .as_str()
                .filter(|effort| efforts.iter().any(|known| known == effort))
                .map(str::to_owned);
            let effort_words = meta["reasoningEfforts"]
                .as_array()
                .into_iter()
                .flatten()
                .take(32)
                .filter_map(|effort| {
                    Some(EffortWords {
                        effort: held(effort["id"].as_str()?, 32),
                        description: held(effort["description"].as_str()?, 1024),
                    })
                })
                .collect();
            Some(ModelChoice {
                value: value.to_owned(),
                name: held(row["name"].as_str().unwrap_or(value), 1024),
                efforts,
                default_effort,
                effort_words,
                default: state["currentModelId"].as_str() == Some(value),
                ..ModelChoice::default()
            })
        })
        .collect();
    Some(DriveEvent::Models { models })
}
