//! The command lines of the two programs (THR-040, the closed list of flags of TH18).

use std::path::PathBuf;

use uuid::Uuid;

use super::*;

fn launch(program: Program, mode: Mode) -> Launch {
    Launch {
        program,
        // Absolute on each system: a path that starts with `/` is relative on Windows.
        path: std::env::temp_dir().join("claude"),
        mode,
        model: Some(Model::new("sonnet").expect("a model")),
        effort: Some(Effort::Low),
        session: SessionStart::New(Uuid::nil()),
        mcp_config: None,
    }
}

#[test]
fn a_claude_command_line_names_its_mode_and_its_session() {
    let args = launch(Program::ClaudeCode, Mode::FullAccess)
        .invocation()
        .expect("absolute")
        .args;
    let joined = args.join(" ");
    assert!(joined.starts_with("-p --input-format stream-json --output-format stream-json"));
    assert!(joined.contains("--permission-prompt-tool stdio --permission-mode bypassPermissions"));
    assert!(joined.ends_with(
        "--model sonnet --effort low --session-id 00000000-0000-0000-0000-000000000000"
    ));
    let plan = launch(Program::ClaudeCode, Mode::Plan)
        .invocation()
        .expect("absolute")
        .args
        .join(" ");
    assert!(plan.contains("--permission-mode plan"), "TH105");
    for mode in [Mode::FullAccess, Mode::AcceptEdits, Mode::Ask, Mode::Plan] {
        let args = launch(Program::ClaudeCode, mode)
            .invocation()
            .expect("absolute")
            .args;
        for refused in [
            "--settings",
            "--setting-sources",
            "--allowedTools",
            "--add-dir",
            "--mcp-config",
            "--dangerously-skip-permissions",
        ] {
            assert!(
                !args.iter().any(|arg| arg == refused),
                "{refused} is not a flag of the runner"
            );
        }
    }
    let mut fork = launch(Program::ClaudeCode, Mode::Ask);
    fork.session = SessionStart::Fork(Uuid::nil());
    assert!(
        fork.invocation()
            .expect("absolute")
            .args
            .join(" ")
            .ends_with("--fork-session")
    );
}

#[test]
fn a_model_name_cannot_become_a_flag_or_a_second_argument() {
    for name in [
        "sonnet",
        "claude-opus-5-5",
        "opus[1m]",
        "gpt-6.1-sol",
        "openrouter/org/model:free",
    ] {
        assert!(Model::new(name).is_ok(), "{name}");
    }
    for name in [
        "",
        "-p",
        "--settings",
        "a b",
        "a;b",
        "a\nb",
        "@ollama/model",
        &"x".repeat(129),
    ] {
        assert_eq!(
            Model::new(name),
            Err(DriveError::Refused { what: "model" }),
            "{name:?}"
        );
    }
}

#[test]
fn a_codex_command_line_is_the_server_alone_and_a_path_must_be_absolute() {
    let args = launch(Program::Codex, Mode::FullAccess)
        .invocation()
        .expect("absolute")
        .args;
    assert_eq!(args, ["app-server"]);
    let mut relative = launch(Program::Codex, Mode::Ask);
    relative.path = PathBuf::from("codex");
    assert_eq!(relative.invocation(), Err(DriveError::RelativeProgram));
}

#[test]
fn thr_069_a_claude_thread_gets_only_the_file_of_its_tree_server() {
    let mut tree = launch(Program::ClaudeCode, Mode::Ask);
    let file = std::env::temp_dir()
        .join("tree-credentials")
        .join("config-x.json");
    tree.mcp_config = Some(file.clone());
    let args = tree.invocation().expect("absolute").args;
    let at = args
        .iter()
        .position(|arg| arg == "--mcp-config")
        .expect("the tree server");
    assert_eq!(args[at + 1], file.to_string_lossy());
    assert_eq!(args.iter().filter(|arg| arg.contains("mcp")).count(), 1);
    for refused in ["--strict-mcp-config", "--allowedTools", "--settings"] {
        assert!(!args.iter().any(|arg| arg == refused));
    }
    let mut codex = launch(Program::Codex, Mode::Ask);
    codex.mcp_config = Some(file);
    assert_eq!(codex.invocation().expect("absolute").args, ["app-server"]);
}

#[test]
fn thr_214_the_record_names_only_the_modes_that_a_start_takes() {
    let modes = |program: Program| program.capabilities().modes;
    assert_eq!(
        modes(Program::ClaudeCode),
        [Mode::Ask, Mode::AcceptEdits, Mode::Plan, Mode::FullAccess]
    );
    assert_eq!(
        modes(Program::Codex),
        [Mode::Ask, Mode::AcceptEdits, Mode::FullAccess],
        "TH105"
    );
    assert_eq!(modes(Program::Grok), [Mode::Ask, Mode::FullAccess]);
}

#[test]
fn thr_214_a_control_of_a_newer_runner_does_not_hide_the_others() {
    let read: Capabilities = serde_json::from_value(serde_json::json!({
        "modes": ["ask"],
        "controls": [{"control": "made_up_later"}, {"control": "images", "seen_at": "1.0"}],
    }))
    .expect("a record with an unknown control");
    let controls: Vec<Control> = read.controls.iter().map(|held| held.control).collect();
    assert_eq!(controls, [Control::Unknown, Control::Images]);
}
