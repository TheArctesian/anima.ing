//! The limits of a native job (PRO-065): the shell that starts the job lowers the limits of the
//! processes and of the size of one file before it starts the sandbox, and the program measures the
//! memory of the processes of the build user and the bytes of its folders again and again.

use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use daemon_core::work::container::JobLimits;
use tokio::process::Command;

use crate::folder::bytes_under;

/// The shell that starts each job.
pub const SHELL: &str = "/bin/bash";

/// The exit code of the start shell when it cannot set a limit, as the code of a runtime that
/// could not make the container.
pub const EXIT_LIMITS: i32 = 125;

/// The script of the start shell. Its arguments are the most processes, the most blocks of 1024
/// bytes in one file, the sandbox profile and the file of the steps. A limit only goes down.
const START: &str = r#"set -u
lower() {
  hard="$(ulimit -H "$1")" || exit 125
  if [ "$hard" = unlimited ] || [ "$hard" -gt "$2" ]; then ulimit "$1" "$2" || exit 125; fi
}
lower -u "$1"
lower -f "$2"
exec /usr/bin/sandbox-exec -p "$3" /bin/sh "$4"
"#;

const PS: &str = "/bin/ps";

/// The longest run of `ps`.
const PS_WAIT: Duration = Duration::from_secs(10);

/// The arguments of [`SHELL`] that start a job in `limits`, under `profile`, with the steps of
/// `steps`. The profile and the path go as arguments, never in the text of the script.
#[must_use]
pub fn start_arguments(limits: &JobLimits, profile: &str, steps: &Path) -> Vec<String> {
    vec![
        "-c".to_owned(),
        START.to_owned(),
        "anima-job".to_owned(),
        limits.processes.max(1).to_string(),
        (limits.disk_bytes / 1024).max(1).to_string(),
        profile.to_owned(),
        steps.to_string_lossy().into_owned(),
    ]
}

/// The resident memory of each process of the user `uid` together; `None` when `ps` cannot run.
pub async fn memory_bytes(uid: u32) -> Option<u64> {
    let mut ps = Command::new(PS);
    ps.args(["-U", &uid.to_string(), "-o", "rss="])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let output = tokio::time::timeout(PS_WAIT, ps.output())
        .await
        .ok()?
        .ok()?;
    let kilobytes = String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .filter_map(|text| text.parse::<u64>().ok())
        .fold(0_u64, u64::saturating_add);
    Some(kilobytes.saturating_mul(1024))
}

/// The bytes of the files below each folder together, on a thread of its own.
pub async fn disk_bytes(folders: Vec<PathBuf>) -> u64 {
    tokio::task::spawn_blocking(move || {
        folders
            .iter()
            .map(|folder| bytes_under(folder))
            .fold(0_u64, u64::saturating_add)
    })
    .await
    .unwrap_or(0)
}
