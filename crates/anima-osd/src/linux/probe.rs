use serde::{Deserialize, Serialize};
use std::{path::Path, process::Stdio, time::Duration};
use tokio::{io::AsyncReadExt, process::Command, time::timeout};

#[derive(Clone, Deserialize, Serialize)]
pub struct Diagnostics {
    pub service_root_read_only: Option<bool>,
    pub monitoring: UnitState,
    pub private_link: UnitState,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitState {
    Active,
    Inactive,
    Failed,
    Activating,
    Deactivating,
    Unknown,
}

pub async fn read(systemctl: &Path) -> Diagnostics {
    let (monitoring, private_link) = tokio::join!(
        unit(systemctl, "anima-daemon.service"),
        unit(systemctl, "anima-link.service")
    );
    Diagnostics {
        service_root_read_only: super::status::read().service_root_read_only,
        monitoring,
        private_link,
    }
}

/// Why a bounded program gave no usable text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    NotStarted,
    TimedOut,
    Refused,
    Unreadable,
}

impl Failure {
    const fn category(self) -> &'static str {
        match self {
            Self::NotStarted => "spawn_failed",
            Self::TimedOut => "timed_out",
            Self::Refused => "exit_failed",
            Self::Unreadable => "invalid_output",
        }
    }
}

pub struct Bounds {
    pub bytes: u64,
    pub time: Duration,
}

pub async fn unit(program: &Path, name: &'static str) -> UnitState {
    let arguments = ["show", "--property=ActiveState", "--value", "--", name];
    let bounds = Bounds {
        bytes: 64,
        time: Duration::from_secs(1),
    };
    match capture(program, &arguments, &bounds).await {
        Ok(value) => match value.trim() {
            "active" => UnitState::Active,
            "inactive" => UnitState::Inactive,
            "failed" => UnitState::Failed,
            "activating" => UnitState::Activating,
            "deactivating" => UnitState::Deactivating,
            _ => unavailable(name, Failure::Unreadable),
        },
        Err(failure) => unavailable(name, failure),
    }
}

fn unavailable(unit: &str, failure: Failure) -> UnitState {
    eprintln!("anima-osd: probe={unit} failure={}", failure.category());
    UnitState::Unknown
}

/// Run one fixed program with a cleared environment; its error output is discarded.
pub async fn capture(
    program: &Path,
    arguments: &[&str],
    bounds: &Bounds,
) -> Result<String, Failure> {
    let mut child = Command::new(program)
        .args(arguments)
        .env_clear()
        .env("LANG", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| Failure::NotStarted)?;
    let result = timeout(bounds.time, collect(&mut child, bounds.bytes))
        .await
        .unwrap_or(Err(Failure::TimedOut));
    if result.is_err() && child.try_wait().map_err(|_| Failure::Unreadable)?.is_none() {
        child.kill().await.map_err(|_| Failure::Unreadable)?;
    }
    result
}

async fn collect(child: &mut tokio::process::Child, limit: u64) -> Result<String, Failure> {
    let stdout = child.stdout.take().ok_or(Failure::Unreadable)?;
    let mut bytes = Vec::new();
    let read = stdout
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| Failure::Unreadable)?;
    if u64::try_from(read).unwrap_or(u64::MAX) > limit {
        return Err(Failure::Unreadable);
    }
    if !child
        .wait()
        .await
        .map_err(|_| Failure::Unreadable)?
        .success()
    {
        return Err(Failure::Refused);
    }
    String::from_utf8(bytes).map_err(|_| Failure::Unreadable)
}
