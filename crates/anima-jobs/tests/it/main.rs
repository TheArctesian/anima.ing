//! Jobs in real rootless containers of the user that runs the tests (task W4, PRO-064 to PRO-067,
//! PRO-006). The cases run one after the other in one test, because the sweep removes each
//! container of a job of this user. With no podman or no `alpine:3` image the test says so and
//! passes; the system unit and its network rule are a human check.
#![cfg(target_os = "linux")]

use std::{
    net::{IpAddr, TcpListener},
    path::{Path, PathBuf},
    time::Duration,
};

use anima_jobs::{
    Context,
    attempt::{self, Attempt, Plan},
    folder,
    network::probe,
    podman::Podman,
    settings::Settings,
    sweep,
};
use daemon_core::work::{
    container::{Image, JobLimits, MachineLimits},
    socket::{Deleted, Ending, Told},
};
use tokio::sync::{mpsc, watch};
use uuid::Uuid;

mod rules;
mod socket;

const PODMAN: &str = "/usr/bin/podman";
const IMAGE: &str = "docker.io/library/alpine:3";

/// The context of the tests, or `None` when this machine cannot run a container.
async fn context(root: &Path) -> Option<Context> {
    let podman = Podman::new(PathBuf::from(PODMAN), Vec::new());
    if !Path::new(PODMAN).exists() {
        return None;
    }
    let digest = tokio::process::Command::new(PODMAN)
        .args(["image", "inspect", IMAGE, "--format", "{{.Digest}}"])
        .output()
        .await
        .ok()
        .filter(|output| output.status.success())?;
    let digest = String::from_utf8(digest.stdout).ok()?;
    let image = Image::try_from(format!("docker.io/library/alpine@{}", digest.trim())).ok()?;
    Some(Context {
        settings: Settings {
            daemon_uid: rustix::process::getuid().as_raw(),
            image,
            podman: PathBuf::from(PODMAN),
            limits: MachineLimits::default(),
            hub: Vec::new(),
        },
        podman,
        root: root.to_path_buf(),
        request: root.join("deny"),
        cgroup: PathBuf::from("/sys/fs/cgroup"),
    })
}

fn limits(seconds: u64) -> JobLimits {
    JobLimits {
        seconds,
        idle_seconds: seconds,
        memory_bytes: 256 << 20,
        disk_bytes: 1 << 30,
        processes: 64,
    }
}

fn attempt(context: &Context, script: &str, seconds: u64) -> Attempt {
    attempt::make(
        context,
        Plan {
            id: Uuid::now_v7(),
            attempt: 1,
            script,
            environment: Vec::new(),
            limits: limits(seconds),
            secrets: Vec::new(),
            waits: false,
        },
    )
    .expect("the folder of the attempt")
}

/// Runs `script` to its end, and gives the ending, the lines and the clean-up.
async fn run(
    context: &Context,
    script: &str,
    stop_after: Option<Duration>,
) -> (Ending, Vec<String>, Attempt) {
    let mut attempt = attempt(context, script, 60);
    let (stop, mut stopped) = watch::channel(false);
    let (lines, mut told) = mpsc::channel(1024);
    let keeper = tokio::spawn(async move {
        if let Some(wait) = stop_after {
            tokio::time::sleep(wait).await;
            let _ = stop.send(true);
        }
        stop
    });
    let ending = attempt.run(context, &mut stopped, &lines).await;
    drop(lines);
    drop(keeper);
    let mut said = Vec::new();
    while let Some(Told::Line { text }) = told.recv().await {
        said.push(text);
    }
    (ending, said, attempt)
}

async fn nothing_stays(context: &Context, attempt: Attempt) {
    let folder = attempt.folder().to_path_buf();
    let cleaned = attempt.clean(context).await;
    assert_eq!(cleaned.isolation, Deleted::Deleted);
    assert_eq!(cleaned.checkout, Deleted::Deleted);
    assert!(!folder.exists(), "the folder of the job stays");
    assert_eq!(
        context.podman.jobs().await,
        Some(Vec::new()),
        "a container stays"
    );
}

/// PRO-065, PRO-006: the job sees its folder only, not the token of the daemon or the home folder
/// of the person, and no variable of the process that started it.
async fn a_job_cannot_read_the_token_or_the_home_folder(context: &Context, home: &Path) {
    let token = home.join("token");
    std::fs::write(&token, "anima_device_SECRETTOKENVALUE\n").expect("the token");
    let script = format!(
        "test ! -e '{token}' && test ! -e '{home}' && ! ls /home/* 2>/dev/null | grep -q . && env",
        token = token.display(),
        home = home.display(),
    );
    let (ending, lines, attempt) = run(context, &script, None).await;
    assert_eq!(ending, Ending::Succeeded, "{lines:?}");
    assert!(!lines.iter().any(|line| line.contains("SECRETTOKENVALUE")));
    assert!(
        !lines.iter().any(|line| line.starts_with("CARGO_")),
        "{lines:?}"
    );
    nothing_stays(context, attempt).await;
}

/// PRO-006, PRO-064: the job does not reach a service on the loopback of the computer.
async fn a_job_does_not_reach_the_service_of_the_computer(context: &Context) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the fake hub");
    listener.set_nonblocking(true).expect("nonblocking");
    let port = listener.local_addr().expect("address").port();
    let script = format!(
        "for host in 127.0.0.1 10.0.2.2 host.containers.internal; do \
         wget -q -T 3 -O - http://$host:{port}/ && echo REACHED $host; done; exit 0"
    );
    let (ending, lines, attempt) = run(context, &script, None).await;
    assert_eq!(ending, Ending::Succeeded, "{lines:?}");
    assert!(
        !lines.iter().any(|line| line.starts_with("REACHED")),
        "{lines:?}"
    );
    assert!(listener.accept().is_err(), "the fake hub was reached");
    nothing_stays(context, attempt).await;
}

/// K10 Section 3, PRO-066: the limits of memory, processes and processors hold in the cgroup of
/// the container.
async fn the_limits_hold_in_the_cgroup_of_the_job(context: &Context) {
    let script = "cat /sys/fs/cgroup/memory.max /sys/fs/cgroup/pids.max /sys/fs/cgroup/cpu.max";
    let (ending, lines, attempt) = run(context, script, None).await;
    assert_eq!(ending, Ending::Succeeded, "{lines:?}");
    assert_eq!(
        lines.first().map(String::as_str),
        Some("268435456"),
        "{lines:?}"
    );
    assert_eq!(lines.get(1).map(String::as_str), Some("64"), "{lines:?}");
    let cpu = lines.get(2).map_or("", String::as_str);
    assert!(!cpu.is_empty() && !cpu.starts_with("max"), "{lines:?}");
    nothing_stays(context, attempt).await;
}

/// PRO-066: a stop ends the job, and the clean-up leaves no container and no folder.
async fn nothing_stays_after_a_stop(context: &Context) {
    let (ending, _, attempt) = run(
        context,
        "echo started; sleep 300",
        Some(Duration::from_secs(3)),
    )
    .await;
    assert_eq!(ending, Ending::Stopped);
    nothing_stays(context, attempt).await;
}

/// K10 Section 3: the machine ends a job at its limit of seconds.
async fn a_job_ends_at_its_limit_of_seconds(context: &Context) {
    let mut attempt = attempt(context, "sleep 300", 2);
    let (_stop, mut stopped) = watch::channel(false);
    let (lines, _told) = mpsc::channel(16);
    assert_eq!(
        attempt.run(context, &mut stopped, &lines).await,
        Ending::LimitSeconds
    );
    nothing_stays(context, attempt).await;
}

/// A step that fails is `step_failed`, not a fault of the isolation.
async fn a_failed_step_is_step_failed(context: &Context) {
    let (ending, _, attempt) = run(context, "exit 3", None).await;
    assert_eq!(ending, Ending::StepFailed);
    nothing_stays(context, attempt).await;
}

/// PRO-066: the sweep at the start removes what a killed program left: a container of a job and
/// a job folder.
async fn the_sweep_removes_what_a_killed_program_left(context: &Context) {
    let mut left = attempt(context, "sleep 300", 300);
    let (_stop, mut stopped) = watch::channel(false);
    let (lines, _told) = mpsc::channel(16);
    let running = tokio::time::timeout(
        Duration::from_secs(3),
        left.run(context, &mut stopped, &lines),
    );
    assert!(running.await.is_err(), "the job ended early");
    drop(left);
    assert_eq!(
        context.podman.jobs().await.map(|names| names.len()),
        Some(1)
    );
    assert_eq!(folder::leftovers(&context.root).len(), 1);
    assert!(sweep::sweep(context).await);
    assert_eq!(context.podman.jobs().await, Some(Vec::new()));
    assert_eq!(folder::leftovers(&context.root), Vec::<PathBuf>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn pro_064_to_067_a_job_runs_alone_in_its_container_and_leaves_nothing() {
    let root = tempfile::tempdir().expect("the root");
    let home = tempfile::tempdir().expect("a home");
    let Some(context) = context(root.path()).await else {
        println!("skipped: no podman or no {IMAGE} image on this machine");
        return;
    };
    assert!(sweep::sweep(&context).await);
    a_job_cannot_read_the_token_or_the_home_folder(&context, home.path()).await;
    a_job_does_not_reach_the_service_of_the_computer(&context).await;
    the_limits_hold_in_the_cgroup_of_the_job(&context).await;
    nothing_stays_after_a_stop(&context).await;
    a_job_ends_at_its_limit_of_seconds(&context).await;
    a_failed_step_is_step_failed(&context).await;
    the_sweep_removes_what_a_killed_program_left(&context).await;
}

/// PRO-064: outside the system unit the computer can send to a private address, so the jobs
/// program is not ready.
#[test]
fn pro_064_the_probe_refuses_a_network_with_no_rule() {
    let hub: [IpAddr; 0] = [];
    assert!(!probe::holds(&hub));
}
