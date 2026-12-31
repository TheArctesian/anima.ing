//! Private, atomic publication of the same-user model address file.

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use daemon_core::model_work::address;
use rustix::fs::{AtFlags, Mode, OFlags};

use crate::config::private_file::{folder_private, no_grants};

pub(super) struct Place {
    root: PathBuf,
    directory: PathBuf,
}

impl Place {
    pub(super) fn locate(home: &Path, env: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let explicit = env(crate::config::home::HOME_VARIABLE).is_some();
        let (root, path) = if explicit {
            (home.to_owned(), address::file(Some(home), None)?)
        } else {
            let root = runtime(&env)?;
            let path = address::file(None, Some(&root))?;
            (root, path)
        };
        let directory = path.parent()?.strip_prefix(&root).ok()?.to_owned();
        Some(Self { root, directory })
    }

    pub(super) fn path(&self) -> PathBuf {
        self.root.join(&self.directory).join(address::FILE)
    }

    pub(super) fn write(&self, bytes: &[u8]) -> io::Result<()> {
        self.publish(address::FILE, bytes)
    }

    pub(super) fn publish(&self, target: &str, bytes: &[u8]) -> io::Result<()> {
        if !folder_private(&self.root)? {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "model address root is not private",
            ));
        }
        let dir = super::super::folders::private_below(&self.root, &self.directory)?;
        let stat = rustix::fs::fstat(&dir)?;
        if stat.st_uid != rustix::process::geteuid().as_raw()
            || stat.st_mode & 0o7777 != 0o700
            || !no_grants(&dir)?
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "model address directory is not private",
            ));
        }
        let temporary = format!(".servers-{}.tmp", uuid::Uuid::now_v7().as_simple());
        let name = temporary.as_str();
        let mode = Mode::from_raw_mode(0o600);
        let flags =
            OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::WRONLY | OFlags::CLOEXEC;
        let fd = rustix::fs::openat(&dir, name, flags, mode)?;
        let mut file = std::fs::File::from(fd);
        let result = (|| -> io::Result<()> {
            rustix::fs::fchmod(&file, mode)?;
            if !no_grants(&file)? {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "model address file gives access to other users",
                ));
            }
            file.write_all(bytes)?;
            file.sync_all()?;
            rustix::fs::renameat(&dir, name, &dir, target)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = rustix::fs::unlinkat(&dir, name, AtFlags::empty());
        }
        result
    }
}

#[cfg(target_os = "linux")]
fn runtime(env: &impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    env("XDG_RUNTIME_DIR").map(PathBuf::from)
}

#[cfg(target_os = "macos")]
fn runtime(_: &impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt as _;

    // getconf exposes confstr(_CS_DARWIN_USER_TEMP_DIR) without taking TMPDIR from the environment.
    let output = std::process::Command::new("/usr/bin/getconf")
        .arg("DARWIN_USER_TEMP_DIR")
        .env_clear()
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let path = std::ffi::OsStr::from_bytes(output.stdout.strip_suffix(b"\n")?);
    Some(PathBuf::from(path))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn runtime(_: &impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    None
}
