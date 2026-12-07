//! The calls of the jobs program to its rootless container runtime. Each argument is from this
//! program or its settings, never text of a job (K10 Section 6).

use std::{
    path::{Path, PathBuf},
    process::{ExitStatus, Stdio},
    time::Duration,
};

use daemon_core::work::container::LABEL;
use tokio::process::{Child, Command};

/// The longest time of one call that is not a job or a pull.
const CALL: Duration = Duration::from_secs(120);

/// The longest time of the pull of the image.
const PULL: Duration = Duration::from_mins(30);

/// The seconds that a stopped job gets before its processes are killed (PRO-066).
pub const STOP_SECONDS: &str = "10";

#[derive(Clone, Debug)]
pub struct Podman {
    program: PathBuf,
    /// The global options of the runtime on this machine, before each command.
    global: Vec<String>,
}

impl Podman {
    #[must_use]
    pub const fn new(program: PathBuf, global: Vec<String>) -> Self {
        Self { program, global }
    }

    fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command
            .args(&self.global)
            .stdin(Stdio::null())
            .kill_on_drop(true);
        command
    }

    /// Starts `podman run` for a job, with its output to this program.
    ///
    /// # Errors
    /// When the runtime cannot start.
    pub fn spawn(&self, arguments: &[String]) -> std::io::Result<Child> {
        let mut command = self.command();
        command
            .args(arguments)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(false);
        command.spawn()
    }

    /// Runs one call and gives its exit status and its output; `None` when it did not end in time.
    async fn call(&self, arguments: &[&str]) -> Option<(ExitStatus, String)> {
        self.call_within(arguments, CALL).await
    }

    async fn call_within(
        &self,
        arguments: &[&str],
        limit: Duration,
    ) -> Option<(ExitStatus, String)> {
        let mut command = self.command();
        command
            .args(arguments)
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let output = tokio::time::timeout(limit, command.output())
            .await
            .ok()?
            .ok()?;
        Some((
            output.status,
            String::from_utf8_lossy(&output.stdout).into_owned(),
        ))
    }

    async fn succeeds(&self, arguments: &[&str]) -> bool {
        self.call(arguments)
            .await
            .is_some_and(|(status, _)| status.success())
    }

    /// Stops a container through its init process, then kills it (PRO-066).
    pub async fn stop(&self, name: &str) -> bool {
        self.succeeds(&["stop", "--ignore", "--time", STOP_SECONDS, name])
            .await
    }

    /// Removes a container with each of its processes; true when it is gone.
    pub async fn remove(&self, name: &str) -> bool {
        let _ = self
            .succeeds(&["rm", "--force", "--ignore", "--time", "0", name])
            .await;
        self.call(&["container", "exists", name])
            .await
            .is_some_and(|(status, _)| status.code() == Some(1))
    }

    /// Removes a job folder as the root of the user namespace of the jobs, so that no right that a
    /// job took away from its own files stops it; `rm` walks no link and no other file system. True
    /// when the folder is gone.
    pub async fn remove_folder(&self, folder: &Path) -> bool {
        let Some(path) = folder.to_str() else {
            return false;
        };
        let _ = self
            .succeeds(&["unshare", "rm", "-rf", "--one-file-system", "--", path])
            .await;
        matches!(std::fs::symlink_metadata(folder), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
    }

    /// Whether the memory limit killed the container.
    pub async fn killed_for_memory(&self, name: &str) -> bool {
        self.call(&["inspect", "--format", "{{.State.OOMKilled}}", name])
            .await
            .is_some_and(|(status, output)| status.success() && output.trim() == "true")
    }

    /// The process of a container on the computer; `Some(0)` when it does not run.
    pub async fn pid(&self, name: &str) -> Option<u32> {
        let (status, output) = self
            .call(&["inspect", "--format", "{{.State.Pid}}", name])
            .await?;
        status.success().then(|| output.trim().parse().ok())?
    }

    /// The names of each container of a job, also of a job of a program that stopped (PRO-066).
    /// `None` when the runtime cannot say.
    pub async fn jobs(&self) -> Option<Vec<String>> {
        let filter = format!("label={LABEL}");
        let (status, output) = self
            .call(&["ps", "--all", "--filter", &filter, "--format", "{{.Names}}"])
            .await?;
        status
            .success()
            .then(|| output.lines().map(str::to_owned).collect())
    }

    pub async fn has_image(&self, image: &str) -> bool {
        self.succeeds(&["image", "exists", image]).await
    }

    /// Gets the image by its digest, so that the registry cannot give a different one.
    pub async fn pull(&self, image: &str) -> bool {
        self.call_within(&["pull", "--quiet", image], PULL)
            .await
            .is_some_and(|(status, _)| status.success())
    }
}
