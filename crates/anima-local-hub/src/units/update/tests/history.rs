//! No service actions or replacement on uncertain H128 eligibility.
use super::{InstallError, Rig, rig};
use crate::units::install;
use anima_database::{Platform, Role};
use std::fs;

fn held(rig: &Rig) {
    let mut actions = 0;
    let (outcome, ran) = rig.outcome(Platform::MacOs, |_| true);
    assert!(
        matches!(outcome, Err(InstallError::HistoryHold)),
        "{outcome:?}"
    );
    assert_eq!(ran, Vec::<String>::new());
    for step_back in [false, true] {
        let request = install::Request {
            step_back,
            ..rig.request()
        };
        let outcome = install::install(&request, &rig.source, |_| {
            actions += 1;
            Ok(true)
        });
        assert!(
            matches!(outcome, Err(InstallError::HistoryHold)),
            "{outcome:?}"
        );
    }
    assert_eq!(actions, 0);
    assert_eq!(rig.installed_program(), "one");
}

#[test]
fn an_existing_cluster_without_live_proof_is_held_before_any_service_action() {
    for body in [
        "exit 0",
        "printf 'history-1134-ready\\nmore'",
        "printf 'history-1134-ready\\n'; exit 1",
        "exit 2",
    ] {
        let rig = rig();
        rig.install();
        fs::write(
            rig.source.program("anima-hub"),
            format!("#!/bin/sh\n{body}\n"),
        )
        .unwrap();
        let _held = crate::run::lock(&rig.folders).unwrap();
        held(&rig);
    }
}

#[test]
fn an_unavailable_or_misdirected_owner_file_cannot_stop_the_unit() {
    let rig = rig();
    rig.install();
    rig.new_programs();
    let file = rig.folders.database().url_file(Role::Owner);
    let expected = fs::read_to_string(&file).unwrap();
    for url in [
        expected.replace("localhost", "elsewhere.invalid"),
        expected.replace("/anima?", "/another?"),
        expected.replace("anima_owner", "anima_hub"),
        format!("{expected}&host=elsewhere.invalid"),
        format!("{expected}\n"),
        format!("{expected}extra"),
    ] {
        fs::write(&file, url).unwrap();
        held(&rig);
    }
    fs::remove_file(&file).unwrap();
    held(&rig);
    assert!(rig.folders.database().cluster().is_dir());
}

#[test]
fn absence_of_programs_or_cluster_is_not_proof_of_a_clean_install() {
    let rig = rig();
    fs::create_dir_all(rig.folders.database().cluster()).unwrap();
    let result = install::install(&rig.request(), &rig.source, |_| {
        panic!("sent a service action")
    });
    assert!(matches!(result, Err(InstallError::HistoryHold)));
    assert!(!rig.folders.programs().exists());
    assert!(!rig.request().unit_file().exists());
}

#[test]
fn automatic_restart_and_interrupted_recovery_wait_for_the_original_cluster() {
    let rig = rig();
    rig.install();
    fs::remove_file(rig.folders.database().url_file(Role::Owner)).unwrap();
    let (outcome, ran) = rig.outcome(Platform::MacOs, |_| true);
    assert!(matches!(outcome, Err(InstallError::HistoryHold)));
    assert_eq!(ran, Vec::<String>::new());
    let previous = rig.folders.programs_replaced();
    fs::rename(rig.folders.programs(), &previous).unwrap();
    let (outcome, ran) = rig.outcome(Platform::MacOs, |_| true);
    assert!(matches!(outcome, Err(InstallError::HistoryHold)));
    assert_eq!(ran, Vec::<String>::new());
    assert!(previous.is_dir());
    assert!(!rig.folders.programs().exists());
}

#[test]
fn a_partial_installation_without_a_database_is_held() {
    let rig = rig();
    rig.install();
    let database = rig.folders.database().root();
    fs::rename(database, rig.folder.path().join("offline")).unwrap();
    rig.new_programs();
    held(&rig);
}

#[test]
fn a_link_or_readable_owner_url_never_reaches_the_candidate() {
    use std::os::unix::fs::{PermissionsExt as _, symlink};
    let rig = rig();
    rig.install();
    rig.new_programs();
    let file = rig.folders.database().url_file(Role::Owner);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    held(&rig);
    let saved = rig.folder.path().join("saved");
    fs::rename(&file, &saved).unwrap();
    symlink(saved, file).unwrap();
    held(&rig);
}

#[test]
fn a_held_update_preserves_the_stop_marker_until_an_explicit_start() {
    let rig = rig();
    rig.install();
    install::stop(&rig.request(), |_| Ok(true)).unwrap();
    fs::remove_file(rig.folders.database().url_file(Role::Owner)).unwrap();
    rig.new_programs();
    held(&rig);
    assert!(rig.folders.stopped_by_operator().exists());
    assert!(!rig.folders.programs_being_copied().exists());
    let mut calls = 0;
    install::start(&rig.request(), |step| {
        calls += 1;
        Ok(!step.args.iter().any(|arg| arg == "print"))
    })
    .unwrap();
    assert!(calls > 0);
    assert!(!rig.folders.stopped_by_operator().exists());
    assert_eq!(rig.installed_program(), "one");
}

#[test]
fn a_repeated_hold_does_not_copy_again_or_start_a_dormant_unit() {
    let rig = rig();
    rig.install();
    fs::write(rig.source.program("anima-hub"), "#!/bin/sh\nexit 1\n").unwrap();
    held(&rig);
    let marker = rig.folders.programs_being_copied().join("inert");
    fs::write(&marker, "still here").unwrap();
    held(&rig);
    assert_eq!(fs::read_to_string(marker).unwrap(), "still here");
}

#[test]
fn only_the_clean_install_can_skip_history_proof() {
    let rig = rig();
    rig.install();
    install::remove(&rig.request(), |_| Ok(true)).unwrap();
    fs::remove_file(rig.folders.database().url_file(Role::Owner)).unwrap();
    assert!(!rig.folders.programs().exists());
    assert!(!rig.request().unit_file().exists());
    let result = install::install(&rig.request(), &rig.source, |_| panic!("service action"));
    assert!(matches!(result, Err(InstallError::HistoryHold)));
    assert!(rig.folders.database().cluster().is_dir());
}
