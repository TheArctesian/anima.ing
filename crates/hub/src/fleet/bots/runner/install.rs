//! The install on demand of an agent program on the hub (THR-290, R-NEW-codev6e): the official
//! program of the vendor goes into the data volume of the hub, the first time a bot on the hub
//! needs it, as the hub user and with no root (BOT-063). The image of the hub holds no vendor
//! program (BOT-031).
//!
//! [`plan`] is pure: it turns a recipe into fixed steps (BOT-061) in a folder of the data volume
//! that the version names. [`install`] is the I/O edge: it downloads the script of the vendor to
//! a file, with a time limit and no redirect, checks its SHA-256 before anything runs, and only
//! then runs it (BOT-062), with a clean environment, in a process group of its own, and a time
//! limit at whose end the whole group is killed. The caller writes the audit entry of BOT-062
//! (`trail::installed`: the source and the SHA-256 that the plan pins) before it calls
//! [`install`]; nothing else runs, as the script must match that SHA-256.
//!
//! What this does not do (TH198, finding 7; the runner container lane): it pins the script, not
//! the program that the script downloads, and it does not turn off the update of the program by
//! itself. The script runs as the hub user, with what that user can read (TH198, finding 1), so
//! nothing calls [`install`] until the runner container of R-NEW-codev6i runs it. The recipe comes from the one catalogue of BOT-040 and
//! BOT-060; the hub keeps no catalogue of its own. The entries of Claude Code and Codex are the
//! tasks `BI2a` and `BI2b` of bots.md, which wait for the approval `BI0`, so no recipe is built in
//! yet.

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use sha2::{Digest, Sha256};

use super::super::model::Program;

#[cfg(test)]
mod tests;

/// The largest script that the hub downloads.
const LARGEST_SCRIPT: usize = 4 * 1024 * 1024;
/// The longest time that the download of the script may take.
const DOWNLOAD_LIMIT: Duration = Duration::from_secs(60);

/// One recipe of the catalogue of BOT-040 for the hub: where the script of the vendor is, its
/// checksum, the version that it installs, and its fixed arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub program: Program,
    /// An `https` address of the vendor.
    pub source: String,
    pub sha256: [u8; 32],
    /// The version that the install pins: letters, digits, `.`, `+` and `-`.
    pub version: String,
    /// The arguments of the script, fixed in the recipe; never text of a person or an agent.
    pub arguments: Vec<String>,
    /// The program that the install leaves, below the folder of the version.
    pub binary: String,
}

/// Why a recipe cannot become a plan (BOT-061, BOT-063).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the source of the recipe is not an https address")]
    Source,
    #[error("the version of the recipe is not a plain version")]
    Version,
    #[error("an argument of the recipe asks for root or holds a control character")]
    Argument,
    #[error("the program of the recipe is not a plain path below its folder")]
    Binary,
}

/// The fixed steps of one install, in a folder of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    source: String,
    sha256: [u8; 32],
    /// `<root>/<program>/<version>`: also the home folder of the install.
    folder: PathBuf,
    arguments: Vec<String>,
    binary: PathBuf,
}

impl Plan {
    /// The `https` address of the script, for the audit entry of BOT-062.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The SHA-256 that the script must have, for the audit entry of BOT-062.
    #[must_use]
    pub const fn sha256(&self) -> &[u8; 32] {
        &self.sha256
    }

    /// The folder of the version; a later install of a different version gets a different one.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The program that a run starts.
    #[must_use]
    pub fn binary(&self) -> &Path {
        &self.binary
    }
}

fn plain_version(version: &str) -> bool {
    (1..=64).contains(&version.len())
        && version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".+-".contains(&byte))
        && !version.starts_with('.')
}

fn fixed_argument(argument: &str) -> bool {
    !argument.chars().any(char::is_control)
        && !argument
            .split_whitespace()
            .any(|word| word == "sudo" || word == "su")
}

fn plain_relative(path: &str) -> bool {
    let path = Path::new(path);
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
}

/// The plan of `recipe` below `root`, the folder of agent programs in the data volume.
///
/// # Errors
/// A [`Refusal`] for a source that is not `https`, a version that is not plain, an argument that
/// asks for root, or a program path that leaves its folder.
pub fn plan(recipe: &Recipe, root: &Path) -> Result<Plan, Refusal> {
    if !recipe.source.starts_with("https://") || recipe.source.chars().any(char::is_whitespace) {
        return Err(Refusal::Source);
    }
    if !plain_version(&recipe.version) {
        return Err(Refusal::Version);
    }
    if !recipe
        .arguments
        .iter()
        .all(|argument| fixed_argument(argument))
    {
        return Err(Refusal::Argument);
    }
    if !plain_relative(&recipe.binary) {
        return Err(Refusal::Binary);
    }
    let folder = root.join(recipe.program.as_str()).join(&recipe.version);
    Ok(Plan {
        source: recipe.source.clone(),
        sha256: recipe.sha256,
        binary: folder.join(&recipe.binary),
        arguments: recipe.arguments.clone(),
        folder,
    })
}

/// Why an install failed. Fixed words and an exit code: never the output of the script.
#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error("the hub runs as root, and an install never runs as root (BOT-063)")]
    Root,
    #[error("the script cannot be downloaded")]
    Download(#[source] reqwest::Error),
    #[error("the address of the script answered with a redirect, which the hub does not follow")]
    Redirected,
    #[error("the script is larger than the hub accepts")]
    TooLarge,
    #[error("the checksum of the script is not the checksum of the recipe")]
    Checksum,
    #[error("the folder of the install cannot be written ({0:?})")]
    Folder(std::io::ErrorKind),
    #[error("the script did not end in time")]
    TimedOut,
    #[error("the script ended with code {0:?}")]
    Exit(Option<i32>),
    #[error("the script left no program")]
    NoBinary,
}

/// Runs `plan` as the hub user: download, checksum, then the script with `/bin/sh`, its home and
/// working folder the folder of the version, an empty environment but `HOME` and `PATH`, in a
/// process group of its own, and at most `limit` of time. When the script ends, or the time is
/// over, each process that is left in its group is killed. The output of the script is not kept
/// and not logged.
///
/// # Errors
/// A [`Failure`]; nothing runs before the checksum matches.
pub async fn install(plan: &Plan, http: &reqwest::Client, limit: Duration) -> Result<(), Failure> {
    if rustix::process::geteuid().is_root() {
        return Err(Failure::Root);
    }
    let script = download(http, &plan.source).await?;
    if Sha256::digest(&script).as_slice() != plan.sha256 {
        return Err(Failure::Checksum);
    }
    let path = plan.folder.join(".install.sh");
    write_script(&plan.folder, &path, &script).map_err(|error| Failure::Folder(error.kind()))?;
    let mut command = tokio::process::Command::new("/bin/sh");
    command
        .arg(&path)
        .args(&plan.arguments)
        .current_dir(&plan.folder)
        .env_clear()
        .env("HOME", &plan.folder)
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .process_group(0)
        .kill_on_drop(true);
    let mut child = command
        .spawn()
        .map_err(|error| Failure::Folder(error.kind()))?;
    let _group = Group(child.id());
    let status = tokio::time::timeout(limit, child.wait())
        .await
        .map_err(|_| Failure::TimedOut)?
        .map_err(|error| Failure::Folder(error.kind()))?;
    if !status.success() {
        return Err(Failure::Exit(status.code()));
    }
    if std::fs::symlink_metadata(&plan.binary).is_err() {
        return Err(Failure::NoBinary);
    }
    Ok(())
}

/// The process group of the script, which [`install`] started as its leader: dropped at the end
/// of the install, it kills each process that is left in it, also a child that the script left
/// in the background (TH198, finding 6).
struct Group(Option<u32>);

impl Drop for Group {
    fn drop(&mut self) {
        let group = (self.0)
            .and_then(|id| i32::try_from(id).ok())
            .and_then(rustix::process::Pid::from_raw);
        if let Some(group) = group {
            // A group that already ended is not an error of the install.
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
        }
    }
}

/// The body at `source`, at most [`LARGEST_SCRIPT`] bytes, in at most [`DOWNLOAD_LIMIT`]. A
/// client that follows a redirect has asked the new address already; the body of an address that
/// is not `source` is refused all the same, so the recipe must name the final address.
async fn download(http: &reqwest::Client, source: &str) -> Result<Vec<u8>, Failure> {
    let mut response = http
        .get(source)
        .timeout(DOWNLOAD_LIMIT)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(Failure::Download)?;
    if response.status().is_redirection() || response.url().as_str() != source {
        return Err(Failure::Redirected);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(Failure::Download)? {
        if body.len() + chunk.len() > LARGEST_SCRIPT {
            return Err(Failure::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

fn write_script(folder: &Path, path: &Path, script: &[u8]) -> std::io::Result<()> {
    use std::{
        fs::{DirBuilder, OpenOptions},
        io::Write as _,
        os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    };
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o700)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(path)?;
    file.write_all(script)?;
    file.sync_all()
}
