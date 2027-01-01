use std::path::PathBuf;

use super::OPENCODE;
use crate::drive::{Answer, DriveEvent, Mode, Program, RequestKind};
use serde_json::{Value, json};

/// `OpenCode` 2.7.0 with a local model and no sign-in: `initialize`, a session with no model, a new
/// session, the answers to "build", to a model and to "plan", then a command in Ask from its name to
/// the refusal. Only the IDs and the folder are changed.
const RECORDED: &str = include_str!("../../tests/fixtures/opencode-setup.jsonl");

fn recorded(line: usize) -> Value {
    serde_json::from_str(RECORDED.lines().nth(line).expect("a line")).expect("JSON")
}

fn set(mode: Mode, files: &[PathBuf]) -> Vec<(&'static str, String)> {
    (OPENCODE.sets)(mode, files)
}

fn settings(files: &[PathBuf]) -> Value {
    let set = set(Mode::Ask, files);
    let (_, text) = set
        .iter()
        .find(|(name, _)| *name == "OPENCODE_CONFIG_CONTENT")
        .expect("the settings");
    serde_json::from_str(text).expect("JSON")
}

/// What the rules decide, as `OpenCode` reads them: the last that fits wins.
fn decides(rules: &Value, action: &str, resource: &str) -> String {
    let fits = |pattern: &str, value: &str| {
        let parts: Vec<&str> = pattern.split('*').collect();
        match parts.as_slice() {
            [whole] => *whole == value,
            [start, end] => value.starts_with(start) && value.ends_with(end),
            [start, within, end] => {
                value.starts_with(start) && value.contains(within) && value.ends_with(end)
            }
            _ => panic!("{pattern}"),
        }
    };
    rules
        .as_array()
        .expect("rules")
        .iter()
        .rfind(|rule| {
            fits(rule["action"].as_str().expect("an action"), action)
                && fits(rule["resource"].as_str().expect("a resource"), resource)
        })
        .and_then(|rule| rule["effect"].as_str())
        .expect("a rule")
        .to_owned()
}

#[test]
fn th262_ask_asks_before_each_act_and_no_agent_has_wider_rules() {
    let settings = settings(&[]);
    assert_eq!(settings["default_agent"], "build");
    let rules = &settings["permissions"];
    for action in [
        "shell",
        "edit",
        "write",
        "external_directory",
        "websearch",
        "skill",
        "a_tool_of_tomorrow",
    ] {
        assert_eq!(decides(rules, action, "x"), "ask", "{action}");
    }
    for (action, resource, effect) in [
        ("read", "src/main.rs", "allow"),
        ("read", ".env", "ask"),
        ("read", "app/.env.local", "ask"),
        ("grep", "x", "allow"),
        ("execute", "x", "deny"),
        ("subagent", "general", "ask"),
        ("subagent", "one-of-the-person", "deny"),
    ] {
        assert_eq!(
            decides(rules, action, resource),
            effect,
            "{action} {resource}"
        );
    }
    // The rules of an agent come after the others, so each agent that can run has them too.
    for agent in ["build", "general", "explore"] {
        assert_eq!(&settings["agents"][agent]["permissions"], rules, "{agent}");
    }
}

#[test]
fn th262_ask_reads_no_settings_of_the_repository_and_full_access_sets_no_rules() {
    let names = |mode| -> Vec<_> { set(mode, &[]).into_iter().map(|(name, _)| name).collect() };
    assert!(names(Mode::Ask).contains(&"OPENCODE_CONFIG_PROJECT_DISABLE"));
    assert_eq!(
        names(Mode::FullAccess),
        [
            "OPENCODE_DISABLE_FREE_MODELS",
            "OPENCODE_DISABLE_AUTOUPDATE"
        ]
    );
}

#[test]
fn th262_a_path_that_opencode_would_read_as_more_than_a_path_is_left_out() {
    let files = [
        "/work/AGENTS.md",
        "/work/{env:HOME}/AGENTS.md",
        "/work/*/AGENTS.md",
    ]
    .map(PathBuf::from);
    assert_eq!(settings(&files)["instructions"], json!(["/work/AGENTS.md"]));
}

#[test]
fn th262_only_ask_and_full_access_are_held_in_the_agent_that_has_the_rules() {
    for mode in [Mode::Ask, Mode::FullAccess] {
        let line = OPENCODE.set_mode("s", mode).expect("a request");
        let sent: Value = serde_json::from_str(&line).expect("JSON");
        assert_eq!(
            sent["params"],
            json!({"sessionId":"s","configId":"mode","value":"build"})
        );
        assert!(OPENCODE.keeps(&recorded(3)["result"]["configOptions"], mode));
        assert!(!OPENCODE.keeps(&recorded(5)["result"]["configOptions"], mode));
    }
    for mode in [Mode::AcceptEdits, Mode::Plan] {
        assert!(!Program::Opencode.holds(mode));
        assert!(OPENCODE.new_session("/work", mode).is_err());
    }
}

#[test]
fn th262_a_session_with_no_model_is_a_missing_sign_in() {
    assert!((OPENCODE.signed_out)(&recorded(1)["error"]));
    assert!(!(OPENCODE.signed_out)(
        &json!({"code":-32603,"message":"Internal error"})
    ));
}

#[test]
fn th262_the_models_come_from_the_session() {
    let Some(DriveEvent::Models { models }) = OPENCODE.models(&recorded(2)["result"]) else {
        panic!("models")
    };
    let named: Vec<_> = models
        .iter()
        .map(|model| (model.value.as_str(), model.default))
        .collect();
    assert_eq!(
        named,
        [("fake/fake-model", true), ("fake/other-model", false)]
    );
}

#[test]
fn th262_a_recorded_question_shows_the_command_and_is_allowed_once() {
    let mut events = OPENCODE.read(recorded(8).to_string().as_bytes());
    let Some(DriveEvent::Request(request)) = events.pop() else {
        panic!("a request")
    };
    assert_eq!(request.kind, RequestKind::Command);
    assert!(request.subject.contains("touch ran"));
    let allowed: Value =
        serde_json::from_str(&OPENCODE.answer(&request, &Answer::Allow).expect("allow"))
            .expect("JSON");
    assert_eq!(allowed["result"]["outcome"]["optionId"], "once");
}

#[test]
fn th262_variables_that_give_opencode_rules_or_a_server_do_not_reach_it() {
    for name in [
        "OPENCODE_CONFIG_CONTENT",
        "OPENCODE_PERMISSION",
        "OPENCODE_SERVER_PASSWORD",
        "OPENCODE_MADE_LATER",
    ] {
        assert!(!(OPENCODE.takes)(name), "{name}");
    }
    for name in [
        "OPENCODE_API_KEY",
        "OPENCODE_CONFIG_DIR",
        "ANTHROPIC_API_KEY",
        "PATH",
    ] {
        assert!((OPENCODE.takes)(name), "{name}");
    }
}
