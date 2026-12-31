use super::COPILOT;
use crate::drive::{Answer, DriveEvent, Launch, Mode, Program, Prompt, RequestKind, SessionStart};
use serde_json::{Value, json};

/// Copilot 1.0.129 with a local model and no sign-in: the answer with no sign-in, the new session,
/// the answers to "off" and "on", an update to "on", an update to autopilot and a question. Only the
/// IDs are changed.
const RECORDED: &str = include_str!("../../tests/fixtures/copilot-setup.jsonl");

fn recorded(line: usize) -> Value {
    serde_json::from_str(RECORDED.lines().nth(line).expect("a line")).expect("JSON")
}

fn blocks(text: &str) -> Vec<String> {
    let prompt = Prompt::plain(text);
    let sent: Value = serde_json::from_str(&COPILOT.prompt(1, "s", &prompt)).expect("JSON");
    sent["params"]["prompt"]
        .as_array()
        .expect("blocks")
        .iter()
        .map(|block| block["text"].as_str().expect("text").to_owned())
        .collect()
}

#[test]
fn th261_the_mode_is_set_with_the_option_and_never_widened() {
    let set = |mode| {
        let line = COPILOT.set_mode("s", mode).expect("a request");
        serde_json::from_str::<Value>(&line).expect("JSON")["params"].clone()
    };
    assert_eq!(
        set(Mode::Ask),
        json!({"sessionId":"s","configId":"allow_all","value":"off"})
    );
    assert_eq!(
        set(Mode::FullAccess),
        json!({"sessionId":"s","configId":"allow_all","value":"on"})
    );
    for mode in [Mode::AcceptEdits, Mode::Plan] {
        assert!(!Program::Copilot.holds(mode));
        assert!(COPILOT.new_session("/work", mode).is_err());
        assert_eq!(COPILOT.set_mode("s", mode), None);
    }
}

#[test]
fn th261_only_the_recorded_answer_for_a_mode_keeps_it() {
    let [off, on] = [2, 3].map(|line| recorded(line)["result"]["configOptions"].clone());
    let [now_on, autopilot] =
        [4, 5].map(|line| recorded(line)["params"]["update"]["configOptions"].clone());
    assert!(COPILOT.keeps(&off, Mode::Ask) && !COPILOT.keeps(&off, Mode::FullAccess));
    assert!(COPILOT.keeps(&on, Mode::FullAccess) && !COPILOT.keeps(&on, Mode::Ask));
    assert!(!COPILOT.keeps(&now_on, Mode::Ask));
    for mode in [Mode::Ask, Mode::FullAccess] {
        assert!(
            !COPILOT.keeps(&autopilot, mode),
            "autopilot is no mode here"
        );
        assert!(!COPILOT.keeps(&Value::Null, mode) && !COPILOT.keeps(&json!([]), mode));
    }
    // An option that is there two times proves nothing.
    let mut twice = off.as_array().expect("options").clone();
    twice.extend(on.as_array().expect("options").clone());
    assert!(!COPILOT.keeps(&Value::Array(twice), Mode::Ask));
}

#[test]
fn th261_a_prompt_that_copilot_could_read_as_a_command_is_not_its_first_block() {
    for text in [
        "/allow-all on",
        " /yolo",
        "\u{a0}/allow-all on",
        "\u{feff}/allow-all on",
        "\n/permissions allow-all",
        "\u{200b}/allow-all on",
        "",
    ] {
        assert_eq!(blocks(text), ["Message:", text], "{text:?}");
    }
    assert_eq!(blocks("Read /allow-all on"), ["Read /allow-all on"]);
    assert_eq!(blocks("été"), ["été"]);
}

#[test]
fn th261_the_models_come_from_the_session() {
    let Some(DriveEvent::Models { models }) = COPILOT.models(&recorded(1)["result"]) else {
        panic!("models")
    };
    let named: Vec<_> = models
        .iter()
        .map(|model| (model.value.as_str(), model.default, model.efforts.len()))
        .collect();
    assert_eq!(named, [("auto", false, 0), ("fake-model", true, 0)]);
}

#[test]
fn th261_a_recorded_question_is_a_command_that_can_be_allowed_once() {
    let mut events = COPILOT.read(recorded(6).to_string().as_bytes());
    let Some(DriveEvent::Request(request)) = events.pop() else {
        panic!("a request")
    };
    assert_eq!(request.kind, RequestKind::Command);
    assert!(request.subject.contains("sleep 7177"));
    let allowed: Value =
        serde_json::from_str(&COPILOT.answer(&request, &Answer::Allow).expect("allow"))
            .expect("JSON");
    assert_eq!(allowed["result"]["outcome"]["optionId"], "allow_once");
}

#[test]
fn th261_variables_that_change_the_permissions_or_the_account_do_not_reach_copilot() {
    for name in [
        "COPILOT_ALLOW_ALL",
        "COPILOT_GITHUB_TOKEN",
        "COPILOT_MADE_LATER",
        "GH_TOKEN",
        "GITHUB_TOKEN",
        "GIT_DIR",
        "GIT_WORK_TREE",
    ] {
        assert!(!(COPILOT.takes)(name), "{name}");
    }
    for name in [
        "COPILOT_HOME",
        "COPILOT_GH_HOST",
        "COPILOT_PLUGIN_DIR_ONLY",
        "PATH",
        "HTTPS_PROXY",
    ] {
        assert!((COPILOT.takes)(name), "{name}");
    }
}

#[test]
fn th261_copilot_starts_as_an_acp_program_that_does_not_replace_itself() {
    let launched = Launch {
        program: Program::Copilot,
        path: "/usr/bin/copilot".into(),
        mode: Mode::Ask,
        model: None,
        effort: None,
        session: SessionStart::New(uuid::Uuid::nil()),
        mcp_config: None,
    }
    .invocation()
    .expect("Ask");
    assert_eq!(launched.args, ["--acp", "--stdio", "--no-auto-update"]);
}
