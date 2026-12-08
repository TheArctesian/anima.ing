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
//!   (finding 1, R-NEW-codev6i).
//!
//! The source and the SHA-256 of a script go to the log of the runner before it runs (BOT-062).
//! They are public values of the catalogue; the audit entry of the hub names the program, the
//! version and the outcome (the frame `installed` of K12 Section 5.2 carries no more).
//!
//! The entries of Claude Code and Codex are `BI2a` and `BI2b` of bots.md, which wait for `BI0`, so
//! the catalogue is empty: an install gives `failed` with the cause `no_recipe`.

use std::{
    io::{self, Write as _},
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
    time::Duration,
};

use anima_runner_channel::message::{
    Code, InstallOutcome, Program, Version,
    from_hub::Install,
    from_runner::{FromRunner, Installed},
};
use sha2::{Digest, Sha256};
use tokio::{io::AsyncWriteExt as _, sync::mpsc};

use crate::{children::Children, privilege::Identity, processes};

#[cfg(test)]
mod tests;

/// The largest script that the runner downloads.
pub const LARGEST_SCRIPT: usize = 4 * 1024 * 1024;

/// The longest install (K12 Section 6).
pub const LIMIT: Duration = Duration::from_secs(600);

/// The longest download of a script, its body included.
pub const DOWNLOAD_LIMIT: Duration = Duration::from_secs(60);

/// The installs that wait for the one before them. The hub sends at most one install of a
/// program at a time (K12 Section 6), so a full queue means a hub that breaks that rule.
pub const QUEUE: usize = 4;

/// The rounds of `SIGKILL` to the processes of the install user at the end of an install.
const SWEEP_ROUNDS: u32 = 10;

/// One recipe of the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub program: Program,
    /// An `https` address of the vendor.
    pub source: &'static str,
    pub sha256: [u8; 32],
    pub version: &'static str,
    /// The fixed arguments of the script; never text of a person or an agent.
    pub arguments: &'static [&'static str],
    /// The program that the install leaves, below the folder of the version.
    pub binary: &'static str,
}

/// The catalogue of the runner (BOT-040, BOT-060): empty until `BI2a` and `BI2b`.
pub const CATALOGUE: &[Recipe] = &[];

/// The recipe of `program` in `catalogue`.
#[must_use]
pub fn recipe(catalogue: &[Recipe], program: Program) -> Option<Recipe> {
    catalogue
        .iter()
        .copied()
        .find(|recipe| recipe.program == program)
}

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

/// The fixed steps of one install, in the folder of its version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub recipe: Recipe,
    /// `<programs>/<program>/<version>`: also the home of the install.
    pub folder: PathBuf,
    pub binary: PathBuf,
}

fn plain_version(version: &str) -> bool {
    (1..=64).contains(&version.len())
        && !version.starts_with('.')
        && version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".+-".contains(&byte))
}

fn plain_relative(path: &str) -> bool {
    let path = Path::new(path);
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
}

fn fixed_argument(argument: &str) -> bool {
    !argument.chars().any(char::is_control)
        && !argument
            .split_whitespace()
            .any(|word| word == "sudo" || word == "su")
}

/// The plan of `recipe` below `programs`, or `None` for a recipe that breaks BOT-061 or BOT-063.
#[must_use]
pub fn plan(recipe: Recipe, programs: &Path) -> Option<Plan> {
    let sound = recipe.source.starts_with("https://")
        && !recipe.source.contains(char::is_whitespace)
        && plain_version(recipe.version)
        && recipe
            .arguments
            .iter()
            .all(|argument| fixed_argument(argument))
        && plain_relative(recipe.binary);
    let folder = programs.join(recipe.program.as_str()).join(recipe.version);
    sound.then(|| Plan {
        recipe,
        binary: folder.join(recipe.binary),
        folder,
    })
}

/// Checks the script against the checksum of the recipe.
///
/// # Errors
/// [`Cause::Checksum`] on a difference.
pub fn verify(script: &[u8], sha256: &[u8; 32]) -> Result<(), Cause> {
    if Sha256::digest(script).as_slice() == sha256 {
        Ok(())
    } else {
        Err(Cause::Checksum)
    }
}

/// The helper `stage`, as the install user: checks the script of `input` again and writes it,
/// mode `0500`, into the folder of the version, which it makes `0755`.
///
/// # Errors
/// [`Cause::Checksum`] or [`Cause::Folder`].
pub fn stage(folder: &Path, sha256: &[u8; 32], script: &[u8]) -> Result<(), Cause> {
    verify(script, sha256)?;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(folder)
        .map_err(|_| Cause::Folder)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o500)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(folder.join(".install.sh"))
        .map_err(|error| {
            if error.raw_os_error() == Some(28) {
                Cause::Disk
            } else {
                Cause::Folder
            }
        })?;
    file.write_all(script).map_err(|_| Cause::Disk)
}

/// The client of the downloads: `https` only, no redirect followed, and a time limit for the
/// whole download.
///
/// # Errors
/// The TLS backend cannot be set up.
pub fn client() -> reqwest::Result<reqwest::Client> {
    client_builder().https_only(true).build()
}

/// The settings of [`client`] without the rule of `https`: no redirect followed, and the time
/// limits. The tests of the install use it on the loopback.
pub fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(DOWNLOAD_LIMIT)
        .connect_timeout(Duration::from_secs(10))
}

/// The body at `source`, at most [`LARGEST_SCRIPT`] bytes. An answer of `3xx`, or one from an
/// address that is not `source`, is refused before a byte of its body is read.
async fn download(http: &reqwest::Client, source: &str) -> Result<Vec<u8>, Cause> {
    let response = http.get(source).send().await.map_err(|_| Cause::Download)?;
    if response.status().is_redirection() || response.url().as_str() != source {
        return Err(Cause::Download);
    }
    let mut response = response.error_for_status().map_err(|_| Cause::Download)?;
    if response
        .content_length()
        .is_some_and(|length| length > LARGEST_SCRIPT as u64)
    {
        return Err(Cause::TooLarge);
    }
    let mut script = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| Cause::Download)? {
        if script.len() + chunk.len() > LARGEST_SCRIPT {
            return Err(Cause::TooLarge);
        }
        script.extend_from_slice(&chunk);
    }
    Ok(script)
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
        return Ok(InstallOutcome::Present);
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
    Ok(InstallOutcome::Installed)
}

/// The install of `program`, as the frame `installed`.
async fn installed(installer: &Installer, request: Install) -> Option<FromRunner> {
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
    Some(FromRunner::Installed(Installed {
        request,
        program,
        version,
        outcome,
        cause,
    }))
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
            && outbound.send(frame).await.is_err()
        {
            return;
        }
    }
}

/// The SHA-256 that the helper `stage` gets as 64 hex digits.
#[must_use]
pub fn parse_sha256(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let mut bytes = [0_u8; 32];
    for (at, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(at * 2..at * 2 + 2)?, 16).ok()?;
    }
    Some(bytes)
}

/// Reads at most [`LARGEST_SCRIPT`] bytes of a script from `input`.
///
/// # Errors
/// [`Cause::TooLarge`] or [`Cause::Folder`].
pub fn read_script(input: &mut impl io::Read) -> Result<Vec<u8>, Cause> {
    use io::Read as _;
    let mut script = Vec::new();
    let limit = u64::try_from(LARGEST_SCRIPT + 1).unwrap_or(u64::MAX);
    input
        .take(limit)
        .read_to_end(&mut script)
        .map_err(|_| Cause::Folder)?;
    if script.len() > LARGEST_SCRIPT {
        Err(Cause::TooLarge)
    } else {
        Ok(script)
    }
}
