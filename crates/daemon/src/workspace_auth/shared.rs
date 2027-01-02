//! Per-container provider profiles on a private tmpfs. Never modify a personal home.
mod lease;
use super::{Event, emit};
use agent_threads::drive::Program;
use daemon_core::wire::{MAX_SIGN_IN_BYTES, is_one_object};
use std::{
    io::{self, Write},
    os::unix::fs::MetadataExt,
    path::Path,
    time::Duration,
};
use tokio::io::AsyncReadExt;
use zeroize::Zeroizing;

pub(super) fn requested() -> bool {
    std::env::var("ANIMA_SHARED_PROVIDER").as_deref() == Ok("1")
}

fn profile(program: Program) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match program {
        Program::Codex => ("CODEX_HOME", "/run/anima-codex", "auth.json"),
        Program::ClaudeCode => (
            "CLAUDE_CONFIG_DIR",
            "/run/anima-claude",
            ".credentials.json",
        ),
        Program::Grok | Program::Copilot | Program::Opencode => return None,
    })
}

fn managed() -> bool {
    std::env::var("ANIMA_MANAGED_OWNER_SOCKET").as_deref() == Ok("/run/anima/owner.sock")
        && std::env::var("HOME").as_deref() == Ok("/home/agent")
}

fn verified(folder: &str) -> io::Result<&Path> {
    use nix::sys::statfs::{TMPFS_MAGIC, statfs};
    let directory = Path::new(folder);
    let meta = directory.symlink_metadata()?;
    if !meta.is_dir()
        || meta.uid() != 1000
        || meta.mode() & 0o077 != 0
        || meta.dev() == Path::new("/run").metadata()?.dev()
        || statfs(directory).map_err(|_| invalid())?.filesystem_type() != TMPFS_MAGIC
    {
        return Err(invalid());
    }
    Ok(directory)
}

pub(crate) fn bind(program: Program, env: &mut Vec<(String, String)>) -> io::Result<()> {
    if !managed() {
        return Ok(());
    }
    let Some((variable, folder, file)) = profile(program) else {
        return Ok(());
    };
    let directory = verified(folder)?;
    let _guard = lease::lock(directory)?;
    if lease::active(directory, file, std::time::SystemTime::now())? {
        env.retain(|(name, _)| name != variable);
        env.push((variable.into(), folder.into()));
    }
    Ok(())
}

/// Inspect the final invocation, after application of any named profile.
pub(crate) fn bound(program: Program, env: &[(String, String)]) -> bool {
    managed()
        && profile(program).is_some_and(|(name, folder, _)| {
            env.iter()
                .any(|(key, value)| key == name && value == folder)
        })
}

pub(crate) fn expire() -> Vec<Program> {
    let mut expired = Vec::new();
    if !managed() {
        return expired;
    }
    for program in [Program::ClaudeCode, Program::Codex] {
        if let Some((_, folder, file)) = profile(program)
            && let Ok(directory) = verified(folder)
            && let Ok(_guard) = lease::lock(directory)
            && !matches!(
                lease::active(directory, file, std::time::SystemTime::now()),
                Ok(true)
            )
        {
            expired.push(program);
        }
    }
    expired
}

fn invalid() -> io::Error {
    io::Error::other("Shared sign-in unavailable")
}

pub(super) async fn receive(program: Program) -> io::Result<()> {
    let (variable, folder, file) = profile(program).ok_or_else(invalid)?;
    let directory = verified(folder)?;
    let _guard = lease::lock(directory)?;
    emit(&Event::SharedReady).await?;
    let mut input = tokio::io::stdin();
    let bytes = tokio::time::timeout(Duration::from_secs(30), async {
        let size = input.read_u32().await? as usize;
        if !(1..=MAX_SIGN_IN_BYTES).contains(&size) {
            return Err(invalid());
        }
        let mut data = Zeroizing::new(vec![0; size]);
        input.read_exact(&mut data).await?;
        if !is_one_object(&data) {
            return Err(invalid());
        }
        Ok(data)
    })
    .await
    .map_err(|_| invalid())??;
    let staging = tempfile::tempdir_in(directory)?;
    let mut temp = tempfile::NamedTempFile::new_in(staging.path())?;
    temp.write_all(&bytes)?;
    drop(bytes);
    let path = staging.path().join(file);
    temp.persist(&path).map_err(|_| invalid())?;
    let mut env =
        crate::threads::runner::login::environment(&std::env::vars().collect::<Vec<_>>()).await;
    env.retain(|(name, _)| name != variable);
    env.push((
        variable.into(),
        staging.path().to_str().ok_or_else(invalid)?.into(),
    ));
    let (provider, executable) = match program {
        Program::Grok | Program::Copilot | Program::Opencode => return Err(invalid()),
        Program::Codex => (crate::sign_ins::Program::Codex, "/bin/codex"),
        Program::ClaudeCode => (crate::sign_ins::Program::ClaudeCode, "/bin/claude"),
    };
    if crate::sign_ins::status::exit_of(Path::new(executable), provider, &env).await != Some(0) {
        return Err(invalid());
    }
    lease::install(directory, file, &path)?;
    emit(&Event::SharedAccepted).await
}
