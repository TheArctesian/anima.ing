//! Read the runner's current local startup status even before its socket exists.

use std::fs::File;
use std::io::Read as _;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;

use agent_threads::startup::{FILE, MAX_AGE, MAX_BYTES, StartupIssue};
use rustix::fs::{Mode, OFlags, open};

pub(super) fn at_socket(socket: &Path) -> Option<StartupIssue> {
    let fd = open(
        socket.with_file_name(FILE),
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
        Mode::empty(),
    )
    .ok()?;
    let file = File::from(fd);
    let meta = file.metadata().ok()?;
    if !meta.is_file()
        || meta.uid() != rustix::process::getuid().as_raw()
        || meta.permissions().mode() & 0o777 != 0o600
        || meta.nlink() != 1
        || meta.len() > MAX_BYTES
        || meta.modified().ok()?.elapsed().ok()? > MAX_AGE
    {
        return None;
    }

    let mut text = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut text).ok()?;
    serde_json::from_slice(&text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;
    use std::os::unix::fs::{OpenOptionsExt as _, symlink};
    use std::time::{Duration, SystemTime};

    #[test]
    fn only_fresh_private_status_files_are_used_before_the_runner_socket_exists() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("runner.sock");
        let path = dir.path().join(FILE);
        let mut file = File::options()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&path)
            .unwrap();
        file.write_all(b"\"holder_locked\"").unwrap();
        assert_eq!(at_socket(&socket), Some(StartupIssue::HolderLocked));

        file.set_modified(SystemTime::now() - (MAX_AGE + Duration::from_secs(1)))
            .unwrap();
        assert_eq!(at_socket(&socket), None);

        file.set_modified(SystemTime::now()).unwrap();
        let elsewhere = dir.path().join("elsewhere");
        std::fs::rename(&path, &elsewhere).unwrap();
        symlink(&elsewhere, &path).unwrap();
        assert_eq!(at_socket(&socket), None);
    }
}
