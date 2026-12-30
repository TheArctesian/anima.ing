use std::{
    thread,
    time::{Duration, Instant},
};

use catalogue::Recipe;
use catalogue_runner::{
    report::{NotRun, Outcome, Reason, Step},
    stop::Stop,
};

use rustix::process::geteuid;

use crate::bench::{Place, application, closed_port, recipe};

const ALIVE: &str = "HTTP/1.1 200 OK\r\n\r\nalive";

fn vaultwarden(limit_seconds: u32) -> (Place, Recipe) {
    let port = application(ALIVE);
    let recipe = recipe("vaultwarden", ("8222", port), limit_seconds);
    (Place::new("vaultwarden"), recipe)
}

const fn failed(step: Step, reason: Reason) -> Outcome {
    Outcome::Failed { step, reason }
}

#[test]
fn host_047_an_entry_passes_is_measured_and_leaves_nothing() {
    let (place, recipe) = vaultwarden(20);
    place.peak("app-1", 700);
    place.peak("app-2", 900);
    let report = place.run(&recipe, &Stop::default());
    assert_eq!(report.outcome, Outcome::Passed);
    assert!(report.removed && place.is_clean());
    assert_eq!(report.version, "1.37.5");
    assert!(report.images.iter().all(|image| image.contains("@sha256:")));
    let measured = report.measured;
    assert_eq!(measured.peak_memory_bytes, Some(900));
    assert_eq!(measured.kept_volumes, ["vaultwarden"]);
    assert_eq!(measured.images.first().map(|one| one.bytes), Some(1500));
    let sizes: Vec<&str> = measured
        .volumes
        .iter()
        .map(|one| one.size.as_str())
        .collect();
    assert_eq!(sizes, ["1.5kB"], "only the volumes of the test");
    assert!(measured.answer_seconds.is_some() && measured.answer_again_seconds.is_some());
    assert!(place.state("calls").contains("--force-recreate"));
}

#[test]
fn host_047_a_tcp_entry_is_reached_in_its_container() {
    let port = application("");
    let place = Place::new("jellyfin");
    let report = place.run(&recipe("jellyfin", ("8096", port), 20), &Stop::default());
    assert_eq!(report.outcome, Outcome::Passed);
    assert_eq!(report.measured.kept_volumes.len(), 3);
}

#[test]
fn host_047_an_engine_that_holds_a_container_is_not_touched() {
    let (place, recipe) = vaultwarden(20);
    place.set("foreign", "somebody\n");
    let report = place.run(&recipe, &Stop::default());
    let reason = NotRun::EngineNotEmpty;
    assert_eq!(report.outcome, Outcome::NotRun { reason });
    let calls = place.state("calls");
    assert!(
        !["pull", "up", "down", "rm"]
            .iter()
            .any(|verb| calls.split_whitespace().any(|word| word == *verb))
    );
}

#[test]
fn host_047_a_failed_download_is_not_a_failed_entry() {
    let (place, recipe) = vaultwarden(20);
    place.set("do-fail-pull", "");
    let report = place.run(&recipe, &Stop::default());
    let reason = NotRun::DownloadFailed;
    assert_eq!(report.outcome, Outcome::NotRun { reason });
    assert!(report.removed && place.is_clean());
}

#[test]
fn host_047_an_application_with_no_healthy_answer_fails_and_is_removed() {
    let place = Place::new("vaultwarden");
    let port = application("HTTP/1.1 502 Bad Gateway\r\n\r\n");
    let report = place.run(&recipe("vaultwarden", ("8222", port), 1), &Stop::default());
    assert_eq!(report.outcome, failed(Step::Install, Reason::NoAnswer));
    assert!(report.removed && place.is_clean());

    let place = Place::new("jellyfin");
    let silent = recipe("jellyfin", ("8096", closed_port()), 1);
    let report = place.run(&silent, &Stop::default());
    assert_eq!(report.outcome, failed(Step::Install, Reason::NoAnswer));
}

#[test]
fn host_047_a_service_that_is_not_healthy_fails_with_its_state() {
    for fault in ["do-unhealthy", "do-exit"] {
        let (place, recipe) = vaultwarden(1);
        place.set(fault, "");
        let report = place.run(&recipe, &Stop::default());
        assert_eq!(report.outcome, failed(Step::Install, Reason::NotHealthy));
        assert_eq!(report.measured.services.len(), 1);
        assert!(place.is_clean());
    }
}

#[test]
fn host_047_a_start_that_does_not_end_is_stopped_at_the_limit() {
    let (place, recipe) = vaultwarden(1);
    place.set("do-hang-start", "");
    let started = Instant::now();
    let report = place.run(&recipe, &Stop::default());
    assert_eq!(report.outcome, failed(Step::Install, Reason::NotHealthy));
    assert!(started.elapsed() < Duration::from_secs(20));
    assert!(place.is_clean());
}

#[test]
fn host_047_a_file_that_a_volume_loses_fails_the_entry() {
    for fault in ["do-lose-file", "do-change-file"] {
        let (place, recipe) = vaultwarden(20);
        place.set(fault, "");
        let report = place.run(&recipe, &Stop::default());
        assert_eq!(report.outcome, failed(Step::Restart, Reason::FileLost));
        assert!(place.is_clean());
    }
}

#[test]
fn host_047_the_clean_up_never_touches_a_container_of_a_different_project() {
    let (place, recipe) = vaultwarden(20);
    place.set("do-foreign-later", "");
    let report = place.run(&recipe, &Stop::default());
    assert_eq!(report.outcome, failed(Step::Remove, Reason::LeftBehind));
    assert!(!report.removed, "the engine is not empty as it was before");
    assert!(place.is_clean());
    assert!(!place.state("calls").contains("somebody"));
}

#[test]
fn host_047_what_the_removal_leaves_fails_the_entry_and_is_removed_by_its_label() {
    let (place, recipe) = vaultwarden(20);
    place.set("do-leave-volume", "");
    let report = place.run(&recipe, &Stop::default());
    assert_eq!(report.outcome, failed(Step::Remove, Reason::LeftBehind));
    assert!(report.removed && place.is_clean());
    let project = place.state("project");
    let calls = place.state("calls");
    let own = format!("label=com.docker.compose.project={}", project.trim());
    assert!(calls.contains(&own));
    assert!(calls.contains(&format!("volume rm -- {}_data", project.trim())));
}

/// A folder without the right to write stands for one that a container made as root. Root can
/// delete it, so these two tests prove nothing for root.
#[test]
fn host_047_files_that_only_root_can_delete_are_deleted_inside_the_folder_of_the_test() {
    let (place, recipe) = vaultwarden(20);
    place.set("do-owned-files", "");
    let report = place.run(&recipe, &Stop::default());
    assert_eq!(report.outcome, Outcome::Passed);
    assert!(report.removed && place.is_clean());
    let calls = place.state("calls");
    assert!(!calls.is_empty(), "the target of the link is still there");
    if !geteuid().is_root() {
        let project = place.state("project");
        let folder = place.path("work").join(project.trim());
        let mount = format!("type=bind,source={},target=", folder.display());
        assert_eq!(calls.matches("source=").count(), 1);
        assert!(calls.contains(&mount));
    }
}

#[test]
fn host_047_a_run_that_leaves_files_is_not_passed() {
    if geteuid().is_root() {
        return;
    }
    let (place, recipe) = vaultwarden(20);
    place.set("do-owned-files", "");
    place.set("do-no-rm", "");
    let report = place.run(&recipe, &Stop::default());
    let reason = NotRun::FilesNotDeleted;
    assert_eq!(report.outcome, Outcome::NotRun { reason });
    assert!(!report.removed);
    place.release();
}

#[test]
fn host_047_a_stop_ends_the_wait_and_still_removes_the_project() {
    let (place, recipe) = vaultwarden(60);
    place.set("do-unhealthy", "");
    let stop = Stop::default();
    let later = stop.clone();
    let asked = thread::spawn(move || {
        thread::sleep(Duration::from_millis(500));
        later.ask();
    });
    let report = place.run(&recipe, &stop);
    asked.join().expect("the thread that asks");
    let reason = NotRun::Interrupted;
    assert_eq!(report.outcome, Outcome::NotRun { reason });
    assert!(report.removed && place.is_clean());
    assert!(place.state("calls").contains(" down --volumes"));
}

#[test]
fn log_007_no_generated_value_is_in_the_report() {
    let recipe = catalogue::shipped()
        .into_iter()
        .find(|recipe| recipe.folder == "nextcloud")
        .expect("a shipped entry");
    let place = Place::new("nextcloud");
    place.set("do-fail-start", "");
    let report = place.run(&recipe, &Stop::default());
    assert_eq!(report.outcome, failed(Step::Install, Reason::NotStarted));
    let form = place.state("form");
    let secrets: Vec<&str> = form
        .split(|one: char| !one.is_ascii_hexdigit())
        .filter(|word| word.len() >= 32)
        .collect();
    // Without the digests of the images, which the report names.
    let text = serde_json::to_string(&report).expect("the report");
    let digests = text.matches("sha256:").count();
    assert!(secrets.len() > digests, "the form holds generated values");
    for secret in secrets {
        assert!(!text.contains(secret) || text.contains(&format!("sha256:{secret}")));
    }
}
