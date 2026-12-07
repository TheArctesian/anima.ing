//! The entry of the jobs program of a Mac. Its launch daemon starts `serve` as root; the program
//! itself starts `probe` and `end` as the build user. Each path is fixed, so that no argument of a
//! different program can move a wall.

use std::{
    ffi::OsString,
    fs::{self, DirBuilder},
    io,
    os::unix::fs::{DirBuilderExt as _, MetadataExt as _, PermissionsExt as _},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Arc,
};

use daemon_core::work::native::{BUILD_USER, JOBS, ROOT, SETTINGS, SOCKET};
use nix::{
    sys::signal::{Signal, kill},
    unistd::{Pid, Uid, User, geteuid, getuid},
};
use tokio::sync::Mutex;

use super::{Context, clean, firewall, probe, settings::Settings, user::BuildUser};
use crate::server;

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("the jobs program of a Mac runs as root, under its launch daemon")]
    NotRoot,
    #[error(transparent)]
    Settings(#[from] super::settings::Error),
    #[error(
        "the build user is missing or is not a user of its own group: run `anima-daemon jobs on`"
    )]
    NoBuildUser,
    #[error("this program and each folder above it must be of root, and only root can write them")]
    Program,
    #[error("a hidden folder cannot be found: {0}")]
    Hidden(PathBuf),
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// Runs the mode of the first argument.
pub fn main(arguments: &[OsString]) -> ExitCode {
    match arguments.split_first() {
        Some((mode, [])) if mode == "serve" => serve().map_or_else(
            |error| {
                eprintln!("anima-jobs: {error}");
                ExitCode::FAILURE
            },
            |()| ExitCode::SUCCESS,
        ),
        Some((mode, rest)) if mode == "probe" => probe::run(rest),
        Some((mode, [])) if mode == "end" => end(),
        _ => {
            eprintln!("Usage: anima-jobs serve");
            ExitCode::FAILURE
        }
    }
}

/// A file or a folder of root that no other user can write.
fn of_root(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|metadata| metadata.uid() == 0 && metadata.mode() & 0o022 == 0)
}

/// The folders that a job must not read, with each link resolved: the home folder of the user of
/// the daemon, which holds its token, and each folder of the settings.
fn hidden(settings: &Settings) -> Result<Vec<PathBuf>, Error> {
    let home = User::from_uid(Uid::from_raw(settings.daemon_uid))
        .ok()
        .flatten()
        .map(|user| user.dir);
    home.into_iter()
        .chain(settings.hidden.iter().cloned())
        .map(|path| fs::canonicalize(&path).map_err(|_| Error::Hidden(path)))
        .collect()
}

/// Makes a folder of root with `mode`, or sets the mode of the folder of root that is there.
fn folder_of_root(path: &Path, mode: u32) -> Result<(), Error> {
    match DirBuilder::new().recursive(true).mode(mode).create(path) {
        Ok(()) if of_root(path) => {
            fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
            Ok(())
        }
        Ok(()) => Err(io::Error::from(io::ErrorKind::PermissionDenied).into()),
        Err(error) => Err(error.into()),
    }
}

fn serve() -> Result<(), Error> {
    if !geteuid().is_root() {
        return Err(Error::NotRoot);
    }
    let settings = Settings::read(Path::new(SETTINGS))?;
    let user = BuildUser::find(settings.daemon_uid).ok_or(Error::NoBuildUser)?;
    let program = std::env::current_exe()?.canonicalize()?;
    if !program.ancestors().all(of_root) {
        return Err(Error::Program);
    }
    let hidden = hidden(&settings)?;
    folder_of_root(Path::new(ROOT), 0o711)?;
    folder_of_root(Path::new(JOBS), 0o711)?;
    let socket = Path::new(SOCKET);
    folder_of_root(socket.parent().unwrap_or(Path::new(ROOT)), 0o755)?;
    let context = Arc::new(Context {
        settings,
        user,
        program,
        hidden,
        loaded: Mutex::new(None),
    });
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        if !clean::sweep(&context).await {
            eprintln!("anima-jobs: a process or a folder of an earlier job is left");
        }
        if !firewall::load(
            context.user.uid,
            &firewall::blocked(&[]).unwrap_or_default(),
        )
        .await
        {
            eprintln!("anima-jobs: the rule of the firewall cannot be loaded now");
        }
        let listener = server::bind(socket)?;
        server::serve(context, listener).await?;
        Ok(())
    })
}

/// Sends KILL to each process of the build user but this one. It refuses to run as root or as a
/// different user, as the same call of root would end each process of the Mac.
fn end() -> ExitCode {
    let (uid, euid) = (getuid(), geteuid());
    let build_user = User::from_uid(uid)
        .ok()
        .flatten()
        .is_some_and(|user| user.name == BUILD_USER);
    if uid.is_root() || euid.is_root() || uid != euid || !build_user {
        eprintln!("anima-jobs: `end` runs only as the build user");
        return ExitCode::FAILURE;
    }
    match kill(Pid::from_raw(-1), Signal::SIGKILL) {
        Ok(()) | Err(nix::errno::Errno::ESRCH) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
