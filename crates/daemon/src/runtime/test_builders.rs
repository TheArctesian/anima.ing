//! Supervise only the disposable Mac test helper. No runner credential enters the daemon.
use super::{Home, HubTarget};
use crate::{config::origin::Reach, work_machine, work_switch};
use daemon_core::wire::WorkRepository;
use std::{path::Path, process::Stdio, time::Duration};
use tokio::process::Command;

const HELPER: &str = include_str!("../../../../deploy/gate-runner/live/guest.py");

fn allowed(dir: &Path) -> bool {
    work_switch::is_on(dir).unwrap_or(false)
        && !work_machine::is_unclean(dir)
        && work_machine::repositories(dir)
            .ok()
            .flatten()
            .is_some_and(|repos| {
                repos.permits(&WorkRepository {
                    forge: "github".to_owned(),
                    owner: "TheArctesian".to_owned(),
                    name: "anima-runner-lab-20261221-b8".to_owned(),
                })
            })
}

pub(super) async fn run(home: Home, target: HubTarget) {
    if !matches!(target.origin.reach(), Reach::Https(_))
        || std::env::var("ANIMA_MANAGED_CODE").as_deref() == Ok("1")
    {
        return;
    }
    let Some(user) = std::env::var_os("HOME") else {
        return;
    };
    let mut ticks = tokio::time::interval(Duration::from_secs(10));
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut worker: Option<tokio::process::Child> = None;
    loop {
        ticks.tick().await;
        let ready = allowed(home.dir())
            && Path::new("/opt/homebrew/bin/tart").is_file()
            && target.credential().await.is_some();
        if worker.as_mut().is_some_and(|child| running(child, ready)) {
            continue;
        }
        worker = if ready { start(&user, &target) } else { None };
    }
}

fn running(child: &mut tokio::process::Child, ready: bool) -> bool {
    if !ready {
        drop(child.stdin.take());
    }
    match child.try_wait() {
        Ok(status) => status.is_none(),
        Err(error) => {
            tracing::warn!(%error,"Cannot check the test helper");
            true
        }
    }
}

fn start(user: &std::ffi::OsStr, target: &HubTarget) -> Option<tokio::process::Child> {
    let result = Command::new("/usr/bin/python3")
        .env_clear()
        .env("HOME", user)
        .env("PATH", "/opt/homebrew/bin:/usr/bin:/bin")
        .args(["-I", "-c", HELPER, "--serve", &target.device.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match result {
        Ok(child) => Some(child),
        Err(error) => {
            tracing::warn!(%error,"Cannot start the Mac test helper");
            None
        }
    }
}
