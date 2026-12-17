pub(super) fn verify(m: &super::Machine) {
    let policy = m.policy();
    let targets = policy.configured_targets();
    let launch = crate::remote_code::wire::LaunchParameters {
        launch: uuid::Uuid::now_v7(),
        account: uuid::Uuid::now_v7(),
        folder: targets[0].folder.join("Timer"),
        program: targets[0].program,
        local_model: None,
        session: None,
        unattended: false,
        access: agent_threads::drive::Mode::Ask,
    };
    let project = targets[0].project;
    assert!(policy.check_launch(project, &launch, &targets).is_err());
    assert!(
        policy
            .prepare_launch(uuid::Uuid::now_v7(), &launch, &targets)
            .is_err()
    );
    assert!(!launch.folder.exists());
    assert!(policy.prepare_launch(project, &launch, &targets).is_ok());
    assert!(m.policy().check_launch(project, &launch, &targets).is_ok());
    assert_eq!(m.policy().configured_targets().len(), 4);
    assert!(policy.prepare_launch(project, &launch, &targets).is_ok());
}
