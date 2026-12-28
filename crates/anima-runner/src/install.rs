//! The install on demand of K12 Section 6 (THR-290, BOT-031, BOT-060 to BOT-063). The recipe comes
//! from the catalogue compiled into the runner; the hub only names the program. The supervisor
//! downloads the script and checks its SHA-256 before anything runs (BOT-062); then the helper
//! `stage` as the install user writes it into the folder of the version, and the script runs as
//! the install user with a clean environment, no input, no kept output and a limit of 10 minutes.
//!
//! TH217 moved the install of TH204 here from the hub, with the fixes of the security read TH198:
//!
//! - The client of the runner ([`client`]) never follows a redirect, so a redirect never makes a
//!   second request; [`install`] refuses an answer of `3xx` before it reads a byte of its body
//!   (finding 7). A recipe names the final address of the script.
//! - The script runs in a process group of its own, and at its end, in each way that it ends
//!   (also a time-out or a cancelled task), the group is killed and then each process of the
//!   install user, so a child that left the group with `setsid` is also ended (finding 6 and its
//!   residual). One install runs at a time ([`serve`]), so this never ends the script of a
//!   different install.
//! - The script cannot read a key of the hub: it runs in the runner container as user 10004
//!   (finding 1, R-771).
//!
//! The source and the SHA-256 of a script go to the log of the runner before it runs (BOT-062).
//! They are public values of the catalogue. The frame `installed` carries them too, so the audit
//! entry `agent.install` of the hub names what ran (K12 Section 5.2).
//!
//! The recipe pins the SHA-256 of the program that the script leaves (TH193): a program that is
//! present, or that the script left, with a different SHA-256 is `failed` with `checksum`, and the
//! drive checks the pin again before each run. The recipe module is [`recipe`]; the script is
//! [`script`].
//!
//! The entries of Claude Code and Codex are in `daemon_core::agents` (`BI2a` and `BI2b` of bots.md),
//! but none is verified yet (no pinned version, no SHA-256), so the catalogue of the runner is
//! empty until task `BI12`: an install gives `failed` with the cause `no_recipe`.

use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
    time::Duration,
};

use anima_runner_channel::message::{
    Code, InstallOutcome, Version,
    from_hub::Install,
    from_runner::{FromRunner, Installed},
};
use tokio::{io::AsyncWriteExt as _, sync::mpsc};

use crate::{children::Children, privilege::Identity, processes};

mod download;
pub mod packages;
mod recipe;
mod script;
#[cfg(test)]
mod tests;

use download::download;
pub use download::{DOWNLOAD_LIMIT, client, client_builder};
pub use recipe::{CATALOGUE, Plan, Recipe, pinned, plan, recipe};
pub use script::{LARGEST_SCRIPT, parse_sha256, read_script, stage, verify};

/// The longest install (K12 Section 6).
pub const LIMIT: Duration = Duration::from_secs(600);

/// The installs that wait for the one before them. The hub sends at most one install of a
/// program at a time (K12 Section 6), so a full queue means a hub that breaks that rule.
pub const QUEUE: usize = 4;

/// The rounds of `SIGKILL` to the processes of the install user at the end of an install.
const SWEEP_ROUNDS: u32 = 10;

/// Why an install failed: the fixed causes of K12 Section 6, and `no_recipe` for a program that
/// the catalogue does not name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Cause {
    #[error("checksum")]
    Checksum,
    #[error("download")]
    Download,
    #[error("too_large")]
    TooLarge,
    #[error("timed_out")]
    TimedOut,
    #[error("exit")]
    Exit,
    #[error("no_binary")]
    NoBinary,
    #[error("folder")]
    Folder,
    #[error("disk")]
    Disk,
    #[error("no_recipe")]
    NoRecipe,
}

/// What an install needs (K12 Section 6).
pub struct Installer {
    pub children: Children,
    /// The install user (10004); never root (BOT-063).
    pub user: Identity,
    /// `programs/` of the volume of the runner.
    pub programs: PathBuf,
    /// The client of [`client`].
    pub http: reqwest::Client,
    pub catalogue: &'static [Recipe],
    /// One install at a time: the end of each ends each process of the install user.
    pub one: tokio::sync::Mutex<()>,
    /// `/proc`, where the end of an install finds each process of the install user.
    pub proc: PathBuf,
}

/// What the script of an install leaves when it ends, in any way, also when the task of the
/// install is cancelled: its process group, and each process of the install user, also one that
/// left the group with `setsid`. The second applies only when the install runs as a user of its
/// own (`Children::switch`), so a test never ends the processes of its own user.
struct Leftovers<'install> {
    group: Option<u32>,
    user: Option<(&'install Path, u32)>,
}

impl Drop for Leftovers<'_> {
    fn drop(&mut self) {
        let group = self
            .group
            .and_then(|id| i32::try_from(id).ok())
            .and_then(rustix::process::Pid::from_raw);
        if let Some(group) = group {
            // A group that already ended is not an error of the install.
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
        }
        if let Some((proc, user)) = self.user {
            // A process that could not be ended keeps running as the install user, which holds
            // no secret; the next install sweeps again.
            let _ = processes::end_all(proc, user, SWEEP_ROUNDS);
        }
    }
}

/// Stages the checked `script` as the install user.
async fn stage_script(plan: &Plan, installer: &Installer, script: &[u8]) -> Result<(), Cause> {
    let hex = crate::place::hex(&plan.recipe.sha256);
    let mut staging = installer.children.helper(installer.user, "stage");
    staging.arg(&plan.folder).arg(hex).stdin(Stdio::piped());
    let mut child = staging.spawn().map_err(|_| Cause::Folder)?;
    if let Some(mut input) = child.stdin.take() {
        input.write_all(script).await.map_err(|_| Cause::Folder)?;
    }
    let staged = child.wait().await.map_err(|_| Cause::Folder)?;
    if staged.success() {
        Ok(())
    } else {
        Err(Cause::Folder)
    }
}

/// Runs `plan` as the install user: `present` when the program is already there, else download,
/// checksum, stage and script, in a process group of its own and at most `limit` of time. When the
/// script ends, or the time is over, each process that it left is ended.
///
/// # Errors
/// A [`Cause`]; nothing runs before the checksum matches.
pub async fn install(
    plan: &Plan,
    installer: &Installer,
    limit: Duration,
) -> Result<InstallOutcome, Cause> {
    if std::fs::symlink_metadata(&plan.binary).is_ok() {
        return checked(plan).await.map(|()| InstallOutcome::Present);
    }
    // An npm archive is never a shell script. Only the deployer may stage a new package.
    if packages::LINUX_X64.contains(&plan.recipe) {
        return Err(Cause::NoRecipe);
    }
    let script = download(&installer.http, plan.recipe.source).await?;
    verify(&script, &plan.recipe.sha256)?;
    stage_script(plan, installer, &script).await?;
    tracing::info!(
        program = plan.recipe.program.as_str(),
        version = plan.recipe.version,
        source = plan.recipe.source,
        sha256 = crate::place::hex(&plan.recipe.sha256),
        "runner.install.script"
    );
    let mut command = installer
        .children
        .command(Path::new("/bin/sh"), installer.user);
    command
        .arg(plan.folder.join(".install.sh"))
        .args(plan.recipe.arguments)
        .current_dir(&plan.folder)
        .env("HOME", &plan.folder)
        .process_group(0);
    let mut script = command.spawn().map_err(|_| Cause::Exit)?;
    let _leftovers = Leftovers {
        group: script.id(),
        user: installer
            .children
            .switch
            .then_some((installer.proc.as_path(), installer.user.0)),
    };
    let status = tokio::time::timeout(limit, script.wait())
        .await
        .map_err(|_| Cause::TimedOut)?
        .map_err(|_| Cause::Exit)?;
    if !status.success() {
        return Err(Cause::Exit);
    }
    if std::fs::symlink_metadata(&plan.binary).is_err() {
        return Err(Cause::NoBinary);
    }
    checked(plan).await.map(|()| InstallOutcome::Installed)
}

/// The program of `plan` has the SHA-256 of its recipe (TH193). The read runs off the runtime: a
/// program can be hundreds of MiB.
pub(crate) async fn checked(plan: &Plan) -> Result<(), Cause> {
    let (binary, sha256) = (plan.binary.clone(), plan.recipe.binary_sha256);
    let pinned = tokio::task::spawn_blocking(move || pinned(&binary, &sha256))
        .await
        .unwrap_or(false);
    if pinned { Ok(()) } else { Err(Cause::Checksum) }
}

/// The install of `program`, as the content of the frame `installed`. It waits for the install
/// before it: a sign-in of the hub (K12 Section 8.4) installs outside the queue of [`serve`].
pub(crate) async fn installed(installer: &Installer, request: Install) -> Option<Installed> {
    let _one = installer.one.lock().await;
    let Install { request, program } = request;
    let recipe = recipe(installer.catalogue, program);
    let plan = recipe.and_then(|recipe| self::plan(recipe, &installer.programs));
    let outcome = match &plan {
        None => Err(Cause::NoRecipe),
        Some(plan) => install(plan, installer, LIMIT).await,
    };
    let version = recipe
        .and_then(|recipe| Version::new(recipe.version))
        .or_else(|| Version::new("0"))?;
    let (outcome, cause) = match outcome {
        Ok(outcome) => (outcome, None),
        Err(cause) => (InstallOutcome::Failed, Code::new(&cause.to_string())),
    };
    tracing::info!(program = program.as_str(), outcome = ?outcome, cause = cause.as_ref().map(Code::as_str), "runner.install");
    Some(Installed {
        request,
        program,
        version,
        outcome,
        cause,
        source: recipe.map(|recipe| recipe.source.to_owned()),
        sha256: recipe.map(|recipe| crate::place::hex(&recipe.sha256)),
    })
}

/// Runs the installs of `requests` one at a time and reports each as `installed`, until the
/// queue closes. Both installs would run as the install user, and the end of each ends each
/// process of that user, so two never run at once.
pub async fn serve(
    installer: Arc<Installer>,
    mut requests: mpsc::Receiver<Install>,
    outbound: mpsc::Sender<FromRunner>,
) {
    while let Some(request) = requests.recv().await {
        if let Some(frame) = installed(&installer, request).await
            && outbound.send(FromRunner::Installed(frame)).await.is_err()
        {
            return;
        }
    }
}
