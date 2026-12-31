use super::{AgentSessionStartInput, AgentThreadLaunchProgram, Caller};

#[test]
fn th231_keeping_a_checkout_requires_a_person_explicitly_choosing_the_hub_and_ask() {
    let mut input = AgentSessionStartInput {
        launch: "launch".into(),
        device: None,
        any_device: false,
        program: AgentThreadLaunchProgram::Codex,
        project: "owner/repository".into(),
        folder: None,
        account: None,
        access: Some("ask".into()),
        prompt: "check the build".into(),
        continues: None,
        local_model: None,
        hub_load: false,
        persist_workspace: Some(true),
    };
    assert!(input.check_saved(Caller::Person).is_ok());
    assert!(input.check_saved(Caller::Unattended).is_err());
    input.any_device = true;
    assert!(input.check_saved(Caller::Person).is_err());
    input.any_device = false;
    input.device = Some("desktop".into());
    assert!(input.check_saved(Caller::Person).is_err());
    input.device = None;
    for mode in [
        None,
        Some("full_access"),
        Some("plan"),
        Some("accept_edits"),
    ] {
        input.access = mode.map(str::to_owned);
        assert!(input.check_saved(Caller::Person).is_err());
    }
    input.persist_workspace = None;
    assert!(input.check_saved(Caller::Unattended).is_ok());
}

#[test]
fn ch23_local_resume_needs_an_explicit_node_and_ask_mode() {
    let mut input = AgentSessionStartInput {
        launch: "launch".into(),
        device: Some("desktop".into()),
        any_device: false,
        program: AgentThreadLaunchProgram::Codex,
        project: "owner/repository".into(),
        folder: None,
        account: None,
        access: Some("local_ask".into()),
        prompt: "review the changes".into(),
        continues: Some("original".into()),
        local_model: Some("@ollama/demo:7b".into()),
        hub_load: false,
        persist_workspace: None,
    };
    assert!(input.check_local().is_ok());
    input.any_device = true;
    assert!(input.check_local().is_err());
    input.any_device = false;
    input.device = None;
    assert!(input.check_local().is_err());
    input.device = Some("desktop".into());
    input.access = Some("ask".into());
    assert!(input.check_local().is_err());
    input.access = Some("local_ask".into());
    input.continues = None;
    assert!(input.check_local().is_err());
}
