use super::*;

#[test]
fn local_agent_managed_workspace_never_uses_the_model_as_a_vendor_argument() {
    use agent_threads::control::{Action, ProviderAddress};
    let start = Action::Start {
        program: Program::Codex,
        provider_address: None,
        folder: PathBuf::from("/home/agent/workspace"),
        mode: Mode::Ask,
        model: Some("@ollama/fixture:7b".into()),
        effort: None,
        speed: None,
        prompt: String::new(),
        program_path: None,
        draft: None,
        attachments: vec![],
        worktree: false,
        base: None,
        profile: None,
    };
    let new = NewThread::of(Action::StartManaged {
        thread: Uuid::new_v4(),
        start: Box::new(start),
    })
    .unwrap();
    assert!(new.model.is_none());
    let Some(ProviderAddress::Local { origin, model }) = &new.provider_address else {
        panic!("missing local route")
    };
    assert!(new.validate_local(origin, model).is_ok());
    assert!(new.validate_local(origin, "other-model").is_err());
    assert!(
        new.validate_local("https://example.invalid", model)
            .is_err()
    );
}
