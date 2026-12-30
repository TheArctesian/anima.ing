use serde_json::json;

use super::*;

#[test]
fn only_the_current_publishable_project_program_pair_can_start() {
    let temp = tempfile::tempdir().unwrap();
    let user = temp.path().canonicalize().unwrap();
    let home = Home::at(user.join("daemon"));
    home.ensure().unwrap();
    let projects = user.join("projects");
    let a = repository(&projects, "app");
    let b = repository(&projects, "other");
    let project = Uuid::from_u128(70);
    let launch = LaunchParameters {
        launch: Uuid::from_u128(71),
        account: Uuid::from_u128(72),
        program: Program::ClaudeCode,
        folder: a.clone(),
        access: Mode::FullAccess,
        shared_source: None,
        local_model: None,
        session: None,
        unattended: false,
        tools: None,
    };
    let candidates = candidates(&launch, b, project);
    assert!(!Policy::read(&home, user.clone()).starts_enabled());
    enable_starts(&home, &projects);
    assert!(
        Policy::read(&home, user.clone())
            .targets(candidates.clone())
            .is_empty()
    );
    enable_sharing(&home);

    let active = Policy::read(&home, user.clone());
    let advertised = active.targets(candidates.clone());
    assert_eq!(advertised.len(), 2);
    assert_eq!(
        active.check_launch(project, &launch, &advertised),
        Ok(Mode::Ask)
    );
    let swapped = LaunchParameters {
        program: Program::Codex,
        ..launch.clone()
    };
    assert_eq!(
        active.check_launch(project, &swapped, &advertised),
        Err(Refusal::TargetUnavailable)
    );

    let path = crate::config::agent_usage::SETTINGS_FILE;
    private_file::write(
        home.dir(),
        path,
        br#"{"excludedRepositories":["github.com/fixture/app"]}"#,
    )
    .unwrap();
    let updated = Policy::read(&home, user);
    assert_eq!(updated.targets(candidates).len(), 1);
    assert_eq!(
        updated.check_launch(project, &launch, &advertised),
        Err(Refusal::TargetUnavailable)
    );
}

fn enable_starts(home: &Home, projects: &Path) {
    private_file::write(
        home.dir(),
        SETTINGS,
        &serde_json::to_vec(&json!({
            "threads": true, "allowedFolders": [projects], "ceiling": "ask"
        }))
        .unwrap(),
    )
    .unwrap();
}

fn repository(projects: &Path, name: &str) -> PathBuf {
    let folder = projects.join(name);
    std::fs::create_dir_all(folder.join(".git")).unwrap();
    std::fs::write(
        folder.join(".git/config"),
        format!("[remote \"origin\"]\n\turl = https://github.com/fixture/{name}.git\n"),
    )
    .unwrap();
    folder
}

fn candidates(launch: &LaunchParameters, b: PathBuf, project: Uuid) -> [Target; 3] {
    [
        Target {
            project,
            folder: launch.folder.clone(),
            program: Program::ClaudeCode,
        },
        Target {
            project,
            folder: launch.folder.clone(),
            program: Program::Grok,
        },
        Target {
            project: Uuid::from_u128(80),
            folder: b,
            program: Program::Codex,
        },
    ]
}

mod sessions;

#[test]
fn local_agent_remote_launch_is_supervised_and_runtime_scoped() {
    let mut start = LaunchParameters {
        launch: Uuid::from_u128(71),
        account: Uuid::from_u128(72),
        program: Program::Codex,
        folder: "/synthetic".into(),
        access: Mode::Ask,
        shared_source: None,
        local_model: Some("@ollama/fixture:7b".into()),
        session: None,
        unattended: false,
        tools: None,
    };
    assert!(start.valid_route());
    start.access = Mode::FullAccess;
    assert!(!start.valid_route());
    start.access = Mode::Ask;
    start.unattended = true;
    assert!(start.valid_route());
    start.access = Mode::FullAccess;
    assert!(!start.valid_route());
    start.access = Mode::Ask;
    start.unattended = false;
    start.local_model = Some("https://vendor.invalid".into());
    assert!(!start.valid_route());
    let mut old_claim = serde_json::to_value(start).unwrap();
    old_claim["access"] = json!("local_ask");
    old_claim.as_object_mut().unwrap().remove("local_model");
    assert!(serde_json::from_value::<LaunchParameters>(old_claim).is_err());
}

#[test]
fn custom_creation_requires_the_exact_offered_private_root_and_current_grant() {
    use std::os::unix::fs::PermissionsExt as _;
    let temp = tempfile::tempdir().unwrap();
    let user = temp.path().canonicalize().unwrap();
    let home = Home::at(user.join("daemon"));
    home.ensure().unwrap();
    let root = user.join("My Projects");
    std::fs::create_dir(&root).unwrap();
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
    let project = Uuid::now_v7();
    let target = Target {
        project,
        folder: root.clone(),
        program: Program::Codex,
    };
    enable_sharing(&home);
    let configure = |grant: &Path| {
        let settings = Settings {
            threads: true,
            allowed_folders: vec![grant.to_owned()],
            ceiling: Mode::Ask,
            targets: vec![target.clone()],
        };
        private_file::write(
            home.dir(),
            SETTINGS,
            &serde_json::to_vec(&settings).unwrap(),
        )
        .unwrap();
        Policy::read(&home, user.clone())
    };
    let mut launch = LaunchParameters {
        launch: Uuid::now_v7(),
        account: Uuid::now_v7(),
        program: Program::Codex,
        folder: root.join("Clock"),
        access: Mode::Ask,
        shared_source: None,
        local_model: None,
        session: None,
        unattended: false,
        tools: None,
    };
    let run = |policy: &Policy, request: &LaunchParameters| {
        policy.prepare_launch(project, request, &policy.configured_targets())
    };
    assert!(run(&configure(&user), &launch).is_err());
    assert!(!launch.folder.exists());
    let policy = configure(&root);
    launch.unattended = true;
    assert!(run(&policy, &launch).is_err());
    launch.unattended = false;
    assert_eq!(run(&policy, &launch), Ok(Mode::Ask));
    assert!(launch.folder.is_dir());
    assert_eq!(policy.configured_targets().len(), 2);
    check_browsing(&policy, &root, project, &launch);
    launch.folder = unshared(&root);
    assert!(run(&policy, &launch).is_err());
    launch.folder = root.join("Clock/nested");
    assert_eq!(run(&policy, &launch), Ok(Mode::Ask));
    assert!(run(&configure(&user), &launch).is_err());
}

fn enable_sharing(home: &Home) {
    private_file::write(
        home.dir(),
        "thread-sync.json",
        br#"{"shareTranscripts":true}"#,
    )
    .unwrap();
}

fn check_browsing(policy: &Policy, root: &Path, project: Uuid, template: &LaunchParameters) {
    use std::os::unix::fs::{DirBuilderExt as _, symlink};
    let folder = root.join("Existing");
    let mut builder = std::fs::DirBuilder::new();
    builder.mode(0o700).create(&folder).unwrap();
    builder.create(root.join(".hidden")).unwrap();
    symlink(&folder, root.join("link")).unwrap();
    let targets = policy.configured_targets();
    assert_eq!(targets.len(), 3);
    assert!(targets.iter().any(|item| item.folder == folder));
    let mut launch = template.clone();
    launch.folder.clone_from(&folder);
    assert_eq!(
        policy.prepare_launch(project, &launch, &targets),
        Ok(Mode::Ask)
    );
    assert!(!projects::registered(&policy.dir, root, &folder));
    launch.folder = folder.join("Nested");
    assert_eq!(
        policy.prepare_launch(project, &launch, &targets),
        Ok(Mode::Ask)
    );
    std::fs::rename(&folder, root.join("Moved")).unwrap();
    symlink(root.join("Moved"), &folder).unwrap();
    assert!(policy.prepare_launch(project, &launch, &targets).is_err());
}

fn unshared(root: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let old = root.join("personal");
    std::fs::create_dir(&old).unwrap();
    std::fs::set_permissions(&old, std::fs::Permissions::from_mode(0o755)).unwrap();
    old
}

#[test]
fn remote_custom_model_requires_consent_on_the_executing_computer() {
    let temp = tempfile::tempdir().unwrap();
    let user = temp.path().canonicalize().unwrap();
    let home = Home::at(user.join("daemon"));
    home.ensure().unwrap();
    let policy = Policy::read(&home, user.clone());
    // At most eight saved ports and eight environment ports can be trusted.
    let model = (8000..8017)
        .map(|port| format!("@local/{port}/org/model"))
        .find(|id| anima_cli::model_address::agent::direct::target(id).is_none())
        .unwrap();
    let mut start = LaunchParameters {
        launch: Uuid::from_u128(71),
        account: Uuid::from_u128(72),
        program: Program::Codex,
        folder: user,
        access: Mode::Ask,
        shared_source: None,
        local_model: Some(model),
        session: None,
        unattended: false,
        tools: None,
    };
    for unattended in [false, true] {
        start.unattended = unattended;
        assert!(start.valid_route());
        assert_eq!(
            policy.check_launch(Uuid::from_u128(70), &start, &[]),
            Err(Refusal::ProgramNotPermitted)
        );
    }
}
