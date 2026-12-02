//! Recover the user's Linux session bus before threads start (CMD-012, MI7).

use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

fn runtime_directory() -> Option<PathBuf> {
    let user = rustix::process::geteuid();
    if user != rustix::process::getuid()
        || std::env::var_os("ANIMA_TOKEN_STORE").as_deref() == Some(OsStr::new("file"))
        || std::env::var_os("ANIMA_TOKEN").is_some_and(|value| !value.is_empty())
        || ["DBUS_SESSION_BUS_ADDRESS", "XDG_RUNTIME_DIR"]
            .iter()
            .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
    {
        return None;
    }
    let path = PathBuf::from(format!("/run/user/{}", user.as_raw()));
    secure_bus(&path, user.as_raw()).then_some(path)
}

fn secure_bus(directory: &Path, user: u32) -> bool {
    let Ok(runtime) = fs::symlink_metadata(directory) else {
        return false;
    };
    if !runtime.is_dir() || runtime.uid() != user || runtime.mode() & 0o077 != 0 {
        return false;
    }
    fs::symlink_metadata(directory.join("bus"))
        .is_ok_and(|bus| bus.file_type().is_socket() && bus.uid() == user)
}

/// Re-exec preserves arguments, standard streams and signals, without mutating a threaded
/// process's environment. The new runtime directory prevents a second re-exec.
pub(super) fn reconnect() -> std::io::Result<()> {
    let Some(directory) = runtime_directory() else {
        return Ok(());
    };
    let error = Command::new(std::env::current_exe()?)
        .args(std::env::args_os().skip(1))
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env("XDG_RUNTIME_DIR", directory)
        .exec();
    Err(error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt as _, symlink};
    use std::os::unix::net::UnixListener;

    #[test]
    fn cmd_012_only_a_private_owned_directory_with_an_owned_socket_is_used() {
        let root = tempfile::tempdir().expect("temporary runtime directory");
        let user = rustix::process::geteuid().as_raw();
        fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700)).unwrap();
        assert!(!secure_bus(root.path(), user));
        let socket = root.path().join("bus");
        fs::write(&socket, b"not a socket").unwrap();
        assert!(!secure_bus(root.path(), user));
        fs::remove_file(&socket).unwrap();
        let _bus = UnixListener::bind(&socket).unwrap();
        assert!(secure_bus(root.path(), user));
        assert!(!secure_bus(root.path(), user.wrapping_add(1)));
        fs::set_permissions(root.path(), fs::Permissions::from_mode(0o750)).unwrap();
        assert!(!secure_bus(root.path(), user));
        fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let link = root.path().join("alias");
        symlink(root.path(), &link).unwrap();
        assert!(!secure_bus(&link, user));
        fs::rename(&socket, root.path().join("real-bus")).unwrap();
        symlink("real-bus", &socket).unwrap();
        assert!(!secure_bus(root.path(), user));
    }
}
