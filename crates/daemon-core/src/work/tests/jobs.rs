//! The pure rules of a job on Linux (task W4): the container floor, the lease, the result and the
//! steps.

use std::{path::Path, time::Duration};

use uuid::Uuid;

use crate::wire::{Limits, WorkState, WorkType};
use crate::work::{
    container::{self, Container, Image, JobLimits, MachineLimits},
    holding::{self, Answered, Held, LEASE, Next},
    socket::{Cleaned, Deleted, Ending, Steps},
    steps,
};

const SHA: &str = "6d0b2d80d80f143f77dcb676e50920100bbb547e39e883454d57f45ab8c31300";

fn limits() -> JobLimits {
    JobLimits {
        seconds: 600,
        idle_seconds: 60,
        memory_bytes: 1 << 30,
        disk_bytes: 1 << 30,
        processes: 512,
    }
}

fn arguments() -> Vec<String> {
    let image =
        Image::try_from(format!("ghcr.io/actions/actions-runner@sha256:{SHA}")).expect("image");
    container::arguments(&Container {
        id: Uuid::nil(),
        attempt: 2,
        image: &image,
        folder: Path::new("/var/lib/anima-jobs/jobs/x-2"),
        limits: &limits(),
        processors: 3,
        environment: &[("ANIMA_RUNNER_VERSION", "2.338.2".to_owned())],
    })
}

#[test]
fn pro_067_the_container_has_no_right_no_socket_and_no_way_to_the_computer() {
    let arguments = arguments();
    for floor in [
        "--init",
        "--read-only",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
        "--pull=never",
        "--log-driver=none",
        "--no-hosts",
        container::NETWORK,
    ] {
        assert!(
            arguments.iter().any(|argument| argument == floor),
            "{floor}"
        );
    }
    assert!(container::NETWORK.contains("allow_host_loopback=false"));
    let mounts: Vec<&String> = arguments
        .iter()
        .filter(|argument| argument.starts_with("type=bind") || argument.contains(".sock"))
        .collect();
    assert_eq!(
        mounts,
        ["type=bind,source=/var/lib/anima-jobs/jobs/x-2,destination=/work"]
    );
    assert!(
        !arguments
            .iter()
            .any(|argument| argument == "--privileged" || argument.starts_with("--volume"))
    );
}

#[test]
fn pro_066_the_container_is_found_by_its_label_and_limits_hold() {
    let arguments = arguments();
    let joined = arguments.join(" ");
    assert!(joined.contains("--label ing.anima.job=00000000-0000-0000-0000-000000000000"));
    assert!(joined.contains("--pids-limit 512"));
    assert!(joined.contains("--cpus 3"));
    assert!(joined.contains(&format!("--memory {0} --memory-swap {0}", 1u64 << 30)));
    assert!(joined.ends_with("/bin/sh /work/.anima/steps"));
}

#[test]
fn image_is_named_by_its_digest() {
    assert!(Image::try_from(format!("a/b@sha256:{SHA}")).is_ok());
    assert!(Image::try_from("a/b:latest".to_owned()).is_err());
    assert!(Image::try_from(format!("-x@sha256:{SHA}")).is_err());
    assert!(Image::try_from("a/b@sha256:abc".to_owned()).is_err());
}

#[test]
fn k10_3_a_job_gets_the_lower_limit_of_the_hub_and_the_machine() {
    let hub = Limits {
        seconds: 100_000,
        idle_seconds: 30,
        memory_bytes: 1 << 20,
        disk_bytes: 1 << 50,
        orphan_seconds: 600,
    };
    let lowered = container::lower(&hub, &MachineLimits::default());
    assert_eq!(lowered.seconds, MachineLimits::default().seconds);
    assert_eq!(lowered.idle_seconds, 30);
    assert_eq!(lowered.memory_bytes, 1 << 20);
    assert_eq!(lowered.disk_bytes, MachineLimits::default().disk_bytes);
}

#[test]
fn k10_3_the_jobs_program_lowers_the_limits_of_the_daemon_again_to_its_own() {
    let asked = JobLimits {
        seconds: u64::MAX,
        idle_seconds: u64::MAX,
        memory_bytes: u64::MAX,
        disk_bytes: u64::MAX,
        processes: u32::MAX,
    };
    let machine = MachineLimits::default();
    let within = asked.within(&machine);
    assert_eq!(within.seconds, machine.seconds);
    assert_eq!(within.idle_seconds, machine.seconds);
    assert_eq!(within.memory_bytes, machine.memory_bytes);
    assert_eq!(within.disk_bytes, machine.disk_bytes);
    assert_eq!(within.processes, machine.processes);
}

#[test]
fn sf_005_a_build_ends_at_its_lease_and_a_runner_at_its_orphan_time() {
    let orphan = Duration::from_secs(600);
    let next =
        |work_type, unreached| holding::next(work_type, Answered::Unreachable, unreached, orphan);
    assert_eq!(next(WorkType::Build, LEASE), Next::Orphan);
    assert_eq!(
        next(
            WorkType::Build,
            LEASE.saturating_sub(Duration::from_secs(1))
        ),
        Next::Go
    );
    assert_eq!(next(WorkType::Runner, LEASE), Next::Go);
    assert_eq!(next(WorkType::Runner, orphan), Next::Orphan);
    let refused =
        |unreached| holding::next(WorkType::Build, Answered::Malformed, unreached, orphan);
    assert_eq!(refused(Duration::ZERO), Next::Go);
    assert_eq!(refused(LEASE), Next::Orphan);
    let stopped = holding::next(
        WorkType::Runner,
        Answered::Reported { stop: true },
        Duration::ZERO,
        orphan,
    );
    assert_eq!(stopped, Next::Stop { report: true });
    let lost = holding::next(
        WorkType::Runner,
        Answered::NotHolder,
        Duration::ZERO,
        orphan,
    );
    assert_eq!(lost, Next::Stop { report: false });
}

#[test]
fn k10_7_the_result_says_why_and_what_the_clean_up_deleted() {
    let failed_clean_up = Cleaned {
        isolation: Deleted::Deleted,
        checkout: Deleted::Failed,
        secrets: Deleted::None,
    };
    assert!(!failed_clean_up.clean());
    let (state, result) = holding::result(Ending::LimitDisk, Held::Ran, failed_clean_up, 12);
    assert_eq!(state, WorkState::Failed);
    assert_eq!(result.cause.as_deref(), Some("limit_disk"));
    assert_eq!(result.cleanup.checkout, "failed");
    let (state, result) =
        holding::result(Ending::Succeeded, Held::SecretFailed, failed_clean_up, 1);
    assert_eq!(state, WorkState::Failed);
    assert_eq!(result.cause.as_deref(), Some("secret_failed"));
    let (state, result) = holding::result(Ending::Idle, Held::Ran, failed_clean_up, 1);
    assert_eq!((state, result.outcome.as_str()), (WorkState::Done, "idle"));
}

#[test]
fn k10_6_the_runner_steps_take_only_a_version_and_a_digest_that_hold() {
    let good = Steps::Runner {
        version: "2.338.2".to_owned(),
        sha256: SHA.to_owned(),
    };
    let (script, environment) = steps::of(&good, "x86_64").expect("steps");
    assert_eq!(script, steps::RUNNER);
    assert!(environment.contains(&("ANIMA_RUNNER_ARCH", "x64".to_owned())));
    assert!(steps::of(&good, "riscv64").is_none());
    for (version, sha256) in [
        ("2.338.2; rm -rf /", SHA),
        ("2.338.2", "$(id)"),
        ("2.338.2", &SHA[1..]),
    ] {
        let bad = Steps::Runner {
            version: version.to_owned(),
            sha256: sha256.to_owned(),
        };
        assert!(steps::of(&bad, "x86_64").is_none(), "{version} {sha256}");
    }
    assert!(!steps::RUNNER.contains("${ACTIONS_RUNNER_INPUT_JITCONFIG}"));
}
