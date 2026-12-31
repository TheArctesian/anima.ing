pub(super) fn verify(m: &super::Machine) {
    let policy = m.policy();
    let targets = policy.configured_targets();
    let launch = crate::remote_code::wire::LaunchParameters {
        launch: uuid::Uuid::now_v7(),
        account: uuid::Uuid::now_v7(),
        folder: targets[0].folder.join("Timer"),
        program: targets[0].program,
        shared_source: None,
        local_model: None,
        session: None,
        unattended: false,
        tools: None,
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

pub(super) fn collision(m: &super::Machine) {
    use super::first_workspace;
    let original = m.folder("Anima-Workspaces");
    std::fs::write(original.join("personal"), b"unchanged").unwrap();
    assert!(first_workspace(&m.home, &m.user).unwrap());
    let private = m.user.join(format!(
        "Anima-Workspaces-{}",
        rustix::process::getuid().as_raw()
    ));
    let offers = m.policy().configured_targets();
    assert_eq!(offers.len(), 2);
    assert!(offers.iter().all(|target| target.folder == private));
    assert!(!m.policy().publishable(&original));
    assert_eq!(
        std::fs::read(original.join("personal")).unwrap(),
        b"unchanged"
    );
    assert!(!first_workspace(&m.home, &m.user).unwrap());
}
