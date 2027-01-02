//! The settings of each program. The key comes from the environment, so no settings file has it.

use serde_json::{Map, Value, json};

use super::Model;
use crate::output::text::shell_word;

/// The variable with the key, in the settings of each program that reads one.
const KEY: &str = "ANIMA_MODEL_KEY";
const SHOW_KEY: &str = "\"$(anima model key show)\"";

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub(super) enum Program {
    ClaudeCode,
    Codex,
    #[value(name = "opencode")]
    OpenCode,
    Pi,
    T3Code,
}

/// The form of API that a program speaks.
#[derive(Clone, Copy, Debug)]
pub(super) enum Needs {
    Chat,
    Responses,
    Messages,
}

pub(super) struct Settings {
    pub file: Option<&'static str>,
    pub text: String,
    /// What the person does with `start`.
    pub then: &'static str,
    pub start: String,
}

impl Program {
    pub const fn needs(self) -> Needs {
        match self {
            Self::ClaudeCode => Needs::Messages,
            Self::Codex => Needs::Responses,
            Self::OpenCode | Self::Pi | Self::T3Code => Needs::Chat,
        }
    }

    /// `models` has at least one model, and the program starts with the first one.
    pub fn settings(self, address: &str, models: &[Model]) -> Settings {
        let first = models[0].name.as_str();
        match self {
            Self::ClaudeCode => claude_code(address, first),
            Self::Codex => codex(address, first),
            Self::OpenCode => Settings {
                file: Some("~/.config/opencode/opencode.json"),
                text: format!("{:#}", opencode(address, models)),
                then: "Then start OpenCode:",
                start: with_key(&format!(
                    "opencode --model {}",
                    shell_word(&format!("anima/{first}"))
                )),
            },
            Self::Pi => Settings {
                file: Some("~/.pi/agent/models.json"),
                text: format!("{:#}", pi(address, models)),
                then: "Then start Pi:",
                start: with_key(&format!(
                    "pi --model {}",
                    shell_word(&format!("anima/{first}"))
                )),
            },
            Self::T3Code => t3_code(first),
        }
    }
}

fn with_key(command: &str) -> String {
    format!("{KEY}={SHOW_KEY} {command}")
}

/// Variables of one start, so Claude Code stays as it is without them.
fn claude_code(address: &str, model: &str) -> Settings {
    let model = shell_word(model);
    Settings {
        file: None,
        text: String::new(),
        then: "Start Claude Code with your model. A plain `claude` stays as it is.",
        start: format!(
            "ANTHROPIC_BASE_URL={address} ANTHROPIC_AUTH_TOKEN={SHOW_KEY} \
             ANTHROPIC_MODEL={model} ANTHROPIC_DEFAULT_HAIKU_MODEL={model} claude"
        ),
    }
}

/// A profile of its own, so Codex stays as it is without it.
fn codex(address: &str, model: &str) -> Settings {
    Settings {
        file: Some("~/.codex/anima.config.toml"),
        // A JSON string is also a string of TOML.
        text: format!(
            "model = {}\nmodel_provider = \"anima\"\nweb_search = \"disabled\"\n\n\
             [model_providers.anima]\nname = \"Anima\"\nbase_url = \"{address}/v1\"\n\
             wire_api = \"responses\"\nenv_key = \"{KEY}\"",
            json!(model)
        ),
        then: "Then start Codex. A plain `codex` stays as it is.",
        start: with_key("codex --profile anima"),
    }
}

fn opencode(address: &str, models: &[Model]) -> Value {
    let entries: Map<_, _> = (models.iter())
        .map(|model| (model.name.clone(), json!({ "name": model.name })))
        .collect();
    json!({
        "$schema": "https://opencode.ai/config.json",
        "provider": { "anima": {
            "npm": "@ai-sdk/openai-compatible",
            "name": "Anima",
            "options": { "baseURL": format!("{address}/v1"), "apiKey": format!("{{env:{KEY}}}") },
            "models": entries,
        } },
    })
}

fn pi(address: &str, models: &[Model]) -> Value {
    let entry = |model: &Model| {
        let mut entry = json!({ "id": model.name });
        if let Some(context) = model.context {
            entry["contextWindow"] = json!(context);
        }
        entry
    };
    json!({ "providers": { "anima": {
        "baseUrl": format!("{address}/v1"),
        "api": "openai-completions",
        "apiKey": format!("${KEY}"),
        "models": models.iter().map(entry).collect::<Vec<_>>(),
    } } })
}

/// T3 Code runs the other programs with their own settings.
fn t3_code(model: &str) -> Settings {
    Settings {
        file: None,
        text: format!(
            "1. Set up OpenCode: anima gateway setup opencode\n\
             2. In T3 Code, open Settings, Providers, OpenCode.\n\
             3. Add the environment variable {KEY} and mark it sensitive.\n\
             4. Add the custom model anima/{model}"
        ),
        then: "This shows the value of the variable:",
        start: "anima model key show".to_owned(),
    }
}
