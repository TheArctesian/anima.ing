//! TH231. One archive per account and repository. Only the supervisor can open it.
//! The slot user runs tar inside a fresh workspace and gets one file descriptor.
//! No Git command, path inside an archive, or checkout content is interpreted by
//! the supervisor. A failed or interrupted save leaves the previous archive intact.

use std::{
    env,
    fs::{self, File, OpenOptions},
    io,
    os::unix::fs::{MetadataExt as _, OpenOptionsExt as _},
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use anima_runner_channel::message::from_hub::SavedWorkspace;
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    process::{Child, Command},
};

use super::{Ending, Life, Prepared, failed};
use crate::{children::Children, place, privilege::Identity};

#[cfg(test)]
mod tests;

const MAX_BYTES: u64 = 512 * 1024 * 1024;
const TRANSFER_TIME: Duration = Duration::from_secs(60);
const TAR: &str = "/usr/bin/tar";

fn root() -> io::Result<PathBuf> {
    let path = env::var_os("ANIMA_RUNNER_WORKSPACES").ok_or(io::ErrorKind::NotFound)?;
    private_folder(Path::new(&path), rustix::process::getuid().as_raw())?;
    rustix::fs::access(Path::new(&path), rustix::fs::Access::WRITE_OK)?;
    Ok(path.into())
}

fn private_folder(path: &Path, owner: u32) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_dir()
        || meta.mode() & 0o777 != 0o700
        || meta.uid() != owner
        || !path.is_absolute()
        || path.canonicalize()? != path
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

pub(in crate::supervisor) fn available() -> bool {
    root().is_ok() && Path::new(TAR).is_file()
}

pub(super) struct Lease {
    _lock: File,
    archive: PathBuf,
}

impl Lease {
    fn acquire(folder: &Path, key: SavedWorkspace) -> Result<Self, Ending> {
        let name = format!("{}-{}", key.account.simple(), key.repository.simple());
        let lock = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
            .open(folder.join(format!("{name}.lock")))
            .map_err(|_| failed("workspace_failed"))?;
        lock.try_lock().map_err(|_| failed("workspace_busy"))?;
        Ok(Self {
            _lock: lock,
            archive: folder.join(format!("{name}.tar")),
        })
    }

    async fn restore(&self, mut tar: Command) -> io::Result<bool> {
        let flags = rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK;
        let input = match OpenOptions::new()
            .read(true)
            .custom_flags(flags.bits().cast_signed())
            .open(&self.archive)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        };
        let metadata = input.metadata()?;
        if !metadata.is_file() || metadata.len() > MAX_BYTES {
            return Err(io::ErrorKind::InvalidData.into());
        }
        tar.args([
            "--extract",
            "--file=-",
            "--no-same-owner",
            "--no-same-permissions",
            "--no-overwrite-dir",
        ])
        .stdin(Stdio::from(input));
        transfer(tar, None, TRANSFER_TIME).await?;
        Ok(true)
    }

    pub(super) async fn save(
        &self,
        children: &Children,
        user: Identity,
        path: &Path,
    ) -> io::Result<()> {
        self.save_bounded(tar(children, user, path)?, MAX_BYTES, TRANSFER_TIME)
            .await
    }

    async fn save_bounded(
        &self,
        mut command: Command,
        limit: u64,
        duration: Duration,
    ) -> io::Result<()> {
        let folder = self.archive.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let stage = folder.join(place::fresh_name()?);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&stage)?;
        // Keep the archive uncompressed and expand sparse files so the byte limit
        // also bounds the file contents restored into the next workspace.
        command
            .args(["--create", "--file=-", "--one-file-system", "--", "."])
            .stdout(Stdio::piped());
        let result = transfer(command, Some((file, limit)), duration)
            .await
            .and_then(|()| fs::rename(&stage, &self.archive));
        if result.is_err() {
            drop(fs::remove_file(&stage));
        }
        result
    }
}

fn tar(children: &Children, user: Identity, path: &Path) -> io::Result<Command> {
    private_folder(path, user.0)?;
    let mut command = children.command(Path::new(TAR), user);
    command.current_dir(path);
    Ok(command)
}

async fn transfer(
    mut command: Command,
    output: Option<(File, u64)>,
    duration: Duration,
) -> io::Result<()> {
    let mut child = command.spawn()?;
    let result = tokio::time::timeout(duration, finish(&mut child, output))
        .await
        .unwrap_or_else(|_| Err(io::ErrorKind::TimedOut.into()));
    if result.is_err() {
        // Reap the slot user's child before the slot can be reused.
        drop(child.kill().await);
    }
    result
}

async fn finish(child: &mut Child, output: Option<(File, u64)>) -> io::Result<()> {
    if let Some((file, limit)) = output {
        let mut pipe = child
            .stdout
            .take()
            .ok_or(io::ErrorKind::BrokenPipe)?
            .take(limit + 1);
        let mut target = tokio::fs::File::from_std(file);
        if tokio::io::copy(&mut pipe, &mut target).await? > limit {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        target.flush().await?;
        target.sync_all().await?;
    }
    if !child.wait().await?.success() {
        return Err(io::Error::other("workspace transfer failed"));
    }
    Ok(())
}

impl Life {
    pub(super) async fn checkout(&self, prepared: &Prepared) -> Result<Option<Lease>, Ending> {
        let Some(key) = prepared.repository.as_ref().and_then(|w| w.saved) else {
            self.clone_repository(prepared).await?;
            return Ok(None);
        };
        let failure = |_| failed("workspace_failed");
        let lease = Lease::acquire(&root().map_err(failure)?, key)?;
        let command = tar(&self.children, prepared.user, &prepared.workspace).map_err(failure)?;
        if !lease.restore(command).await.map_err(failure)? {
            self.clone_repository(prepared).await?;
        }
        Ok(Some(lease))
    }
}
