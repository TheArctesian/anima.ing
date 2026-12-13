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
};

use anima_runner_channel::message::from_hub::SavedWorkspace;
use tokio::process::Command;

use super::{Ending, Life, Prepared, failed};
use crate::{children::Children, place, privilege::Identity};

#[cfg(test)]
mod tests;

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
        let input = match File::open(&self.archive) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        };
        tar.args([
            "--extract",
            "--file=-",
            "--no-same-owner",
            "--no-same-permissions",
            "--no-overwrite-dir",
        ])
        .stdin(Stdio::from(input));
        run(tar).await?;
        Ok(true)
    }

    pub(super) async fn save(
        &self,
        children: &Children,
        user: Identity,
        path: &Path,
    ) -> io::Result<()> {
        let folder = self.archive.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let stage = folder.join(place::fresh_name()?);
        let mut command = tar(children, user, path)?;
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&stage)?;
        let result = async {
            command
                .args([
                    "--create",
                    "--sparse",
                    "--file=-",
                    "--one-file-system",
                    "--",
                    ".",
                ])
                .stdout(Stdio::from(file.try_clone()?));
            run(command).await?;
            tokio::task::spawn_blocking(move || file.sync_all()).await??;
            fs::rename(&stage, &self.archive)
        }
        .await;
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

async fn run(mut command: Command) -> io::Result<()> {
    if command.status().await?.success() {
        Ok(())
    } else {
        Err(io::Error::other("workspace transfer failed"))
    }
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
