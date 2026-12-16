//! Only the staged or byte-matched local Hub may read this exact owner URL.
//! The child compares stdin with the file before using the URL. No output is logged.
use std::io::{self, Read as _, Write as _};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use anima_database::Role;
use zeroize::Zeroizing;

use super::InstallError;
use crate::{Carried, Folders, account, members, plain_file};

const READY: &[u8] = b"history-1134-ready\n";
const LIMIT: Duration = Duration::from_secs(10);

pub(super) fn check(folders: &Folders, carried: &Carried) -> Result<(), InstallError> {
    if run(folders, carried, LIMIT).unwrap_or(false) {
        Ok(())
    } else {
        Err(InstallError::HistoryHold)
    }
}

fn run(folders: &Folders, carried: &Carried, limit: Duration) -> io::Result<bool> {
    let spec = members::migration(carried, folders);
    if account::trusted(folders, &spec.program).is_err() {
        return Ok(false);
    }
    let database = folders.database();
    let url = owner_url(folders)?;
    let mut command = Command::new(spec.program);
    command.env_clear();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(0x0800_0000);
        if let Some(root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", root);
        }
    }
    let mut child = command
        .args(spec.args)
        .arg("--check-history")
        .arg(database.cluster())
        .envs(spec.env)
        .current_dir(folders.root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let matched = exchange(&mut child, url, limit);
    if !matches!(matched, Ok(true)) {
        let _ = child.kill();
        child.wait()?;
    }
    matched
}

// Bound both directions even if the child never reads stdin or a descendant holds stdout.
fn exchange(child: &mut Child, url: Zeroizing<String>, limit: Duration) -> io::Result<bool> {
    let started = Instant::now();
    let mut input = child.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let output = child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let (tx, rx) = mpsc::channel();
    thread::Builder::new().spawn(move || {
        let sent = input.write_all(url.as_bytes()).is_ok();
        drop(input);
        drop(url);
        let mut bytes = Vec::new();
        let ok = sent
            && output
                .take(READY.len() as u64 + 1)
                .read_to_end(&mut bytes)
                .is_ok()
            && bytes == READY;
        let _ = tx.send(ok);
    })?;
    if rx.recv_timeout(limit) != Ok(true) {
        return Ok(false);
    }
    while started.elapsed() < limit {
        if let Some(status) = child.try_wait()? {
            return Ok(status.success());
        }
        thread::sleep(Duration::from_millis(20));
    }
    Ok(false)
}

pub(super) fn owner_url(folders: &Folders) -> io::Result<Zeroizing<String>> {
    let file = folders.database().url_file(Role::Owner);
    account::trusted(folders, &file).map_err(|_| io::ErrorKind::PermissionDenied)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if file.symlink_metadata()?.mode() & 0o077 != 0 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
    }
    let url = Zeroizing::new(plain_file::read_text(&file, 4096)?);
    if !matches_url(&url, &endpoint(folders)?) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(url)
}

fn matches_url(text: &str, target: &str) -> bool {
    text.strip_prefix("postgres://anima_owner:")
        .and_then(|tail| tail.split_once('@'))
        .is_some_and(|(password, endpoint)| {
            password.len() == 48
                && password.bytes().all(|byte| byte.is_ascii_hexdigit())
                && endpoint == target
        })
}

fn encode(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut text = String::new();
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            text.push(char::from(byte));
        } else {
            let _ = write!(text, "%{byte:02X}");
        }
    }
    text
}

#[cfg(unix)]
pub(super) fn endpoint(folders: &Folders) -> io::Result<String> {
    let path = folders.database().socket_folder();
    if !path.is_absolute() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(format!(
        "localhost:5432/anima?host={}",
        encode(path.as_os_str().as_encoded_bytes())
    ))
}

#[cfg(windows)]
pub(super) fn endpoint(folders: &Folders) -> io::Result<String> {
    let directory = folders.database().root().join("connection");
    let file = directory.join("port");
    let cert = directory.join("server.crt");
    for path in [&file, &cert] {
        account::trusted(folders, path).map_err(|_| io::ErrorKind::PermissionDenied)?;
    }
    let port = plain_file::read_text(&file, 16)?
        .trim()
        .parse::<u16>()
        .ok()
        .filter(|port| *port != 0)
        .ok_or(io::ErrorKind::InvalidData)?;
    let pin = cert.to_str().ok_or(io::ErrorKind::InvalidData)?;
    Ok(windows_target(port, pin))
}

#[cfg(any(test, windows))]
fn windows_target(port: u16, pin: &str) -> String {
    format!(
        "127.0.0.1:{port}/anima?sslmode=verify-full&sslrootcert={}",
        encode(pin.as_bytes())
    )
}

#[cfg(test)]
mod tests {
    use super::{encode, matches_url, windows_target};

    #[test]
    fn db_002_the_pin_port_and_database_are_exact() {
        let target = windows_target(45321, r"C:\Hub Files\connection\server.crt");
        let expected = "127.0.0.1:45321/anima?sslmode=verify-full&sslrootcert=C%3A%5CHub%20Files%5Cconnection%5Cserver.crt";
        assert_eq!(target, expected);
        let owner = format!("postgres://anima_owner:{}@{expected}", "ab".repeat(24));
        assert!(matches_url(&owner, &target));
        for text in [
            owner.replace("45321", "45322"),
            owner.replace("verify-full", "disable"),
            owner.replace("server.crt", "other.crt"),
            owner.replace("127.0.0.1", "localhost"),
        ] {
            assert!(!matches_url(&text, &target));
        }
    }

    #[test]
    fn db_002_the_socket_is_encoded_as_a_single_host() {
        assert_eq!(
            encode(b"/run/app support/pg"),
            "%2Frun%2Fapp%20support%2Fpg"
        );
        assert_eq!(encode(b"/a+b&port=1%"), "%2Fa%2Bb%26port%3D1%25");
    }
}
