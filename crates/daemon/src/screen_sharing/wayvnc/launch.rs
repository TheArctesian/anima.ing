use super::{Error, Request};
use crate::config::home::Home;
use std::{
    fs::{File, OpenOptions},
    os::unix::{
        fs::{MetadataExt as _, OpenOptionsExt as _},
        process::CommandExt as _,
    },
    path::{Path, PathBuf},
    process::{ExitCode, Stdio},
};
use tokio::io::AsyncWriteExt as _;
use zeroize::Zeroizing;

pub(super) fn claim(home: &Home) -> Result<File, Error> {
    home.ensure().map_err(|_| Error::Enrolment)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(home.dir().join("wayvnc-lock"))
        .map_err(|_| Error::Busy)?;
    rustix::fs::flock(&file, rustix::fs::FlockOperation::NonBlockingLockExclusive)
        .map_err(|_| Error::Busy)?;
    Ok(file)
}

pub(super) fn runtime() -> Result<tempfile::TempDir, Error> {
    let folder = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or(Error::Session)?;
    let metadata = std::fs::symlink_metadata(&folder).map_err(|_| Error::Session)?;
    if !folder.is_absolute()
        || !metadata.is_dir()
        || metadata.uid() != rustix::process::getuid().as_raw()
        || metadata.mode() & 0o077 != 0
    {
        return Err(Error::Session);
    }
    tempfile::Builder::new()
        .prefix("anima-screen-")
        .tempdir_in(folder)
        .map_err(|_| Error::Session)
}

fn trusted(program: &Path) -> bool {
    let Ok(program) = program.canonicalize() else {
        return false;
    };
    if program.file_name().is_none_or(|name| name != "wayvnc") || !program.is_file() {
        return false;
    }
    program.ancestors().all(|path| {
        std::fs::metadata(path).is_ok_and(|m| {
            (m.uid() == 0 || m.uid() == rustix::process::getuid().as_raw())
                && (m.mode() & 0o022 == 0 || m.is_dir() && m.mode() & 0o1000 != 0)
        })
    })
}

pub(super) async fn start(
    request: &Request,
    runtime: &tempfile::TempDir,
    password: &str,
) -> Result<tokio::process::Child, Error> {
    if !trusted(&request.program) {
        return Err(Error::Bundle);
    }
    let control = runtime.path().join("control");
    let mut command =
        tokio::process::Command::new(std::env::current_exe().map_err(|_| Error::Host)?);
    command
        .arg("screen-sharing-exec")
        .arg(std::process::id().to_string())
        .arg(&request.program)
        .arg(control);
    if let Some(output) = &request.output {
        if output.is_empty() || output.len() > 128 || output.chars().any(char::is_control) {
            return Err(Error::Request);
        }
        command.arg(output);
    }
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let mut child = command.spawn().map_err(|_| Error::Host)?;
    let config = Zeroizing::new(format!(
        "enable_auth=true\nrelax_encryption=true\nallow_broken_crypto=true\npassword={password}\naddress=127.0.0.1\nport=5900\n"
    ));
    let mut stdin = child.stdin.take().ok_or(Error::Host)?;
    stdin
        .write_all(config.as_bytes())
        .await
        .map_err(|_| Error::Host)?;
    drop(stdin);
    Ok(child)
}

/// Runs before Tokio creates threads; exec preserves the parent-death signal.
#[must_use]
pub fn exec_mode() -> Option<ExitCode> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("screen-sharing-exec")) {
        return None;
    }
    let parent = args
        .next()
        .and_then(|s| s.to_str().and_then(|s| s.parse::<u32>().ok()));
    let program = args.next().map(PathBuf::from);
    let control = args.next();
    let output = args.next();
    let result = (|| {
        let parent = parent.ok_or(Error::Request)?;
        let program = program.ok_or(Error::Request)?;
        if args.next().is_some() || !trusted(&program) {
            return Err(Error::Bundle);
        }
        rustix::process::set_parent_process_death_signal(Some(rustix::process::Signal::KILL))
            .map_err(|_| Error::Host)?;
        if rustix::process::getppid()
            .is_none_or(|pid| pid.as_raw_nonzero().get().cast_unsigned() != parent)
        {
            return Err(Error::Host);
        }
        let tree = program
            .parent()
            .and_then(Path::parent)
            .ok_or(Error::Bundle)?;
        let mut command = std::process::Command::new(&program);
        command
            .env_remove("LD_LIBRARY_PATH")
            .env_remove("LD_PRELOAD")
            .env_remove("LD_AUDIT")
            .env_remove("XKB_CONFIG_EXTRA_PATH")
            .env("XKB_CONFIG_ROOT", tree.join("share/X11/xkb"))
            .args(["-C", "/proc/self/fd/0", "-R", "-L", "quiet", "-S"])
            .arg(control.ok_or(Error::Request)?);
        if let Some(output) = output {
            command.arg("-o").arg(output);
        }
        command.arg("127.0.0.1:5900");
        let _error = command.exec();
        Err::<(), Error>(Error::Host)
    })();
    Some(if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
