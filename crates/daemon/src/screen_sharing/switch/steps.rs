//! The steps of the switch that touch the system: files, `systemctl` and `anima-link`.

use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::Path;
use std::time::Duration;

use tokio::process::Command;

use super::SwitchError;
use super::places::{Link, UNIT, open_ports};

/// How long one `systemctl` may take; `restart` waits for the host to be ready.
const SYSTEMCTL_DEADLINE: Duration = Duration::from_secs(90);
const LINK_DEADLINE: Duration = Duration::from_secs(10);
/// The app's saved choice in the link's device folder (LVS-W2).
const APP_CHOICE: &str = "wayvnc-on";

/// Copies the bundle with no group or other write anywhere, as the host's trust check needs,
/// then puts it in place of the old copy. The sources of the package stay out.
pub fn copy_bundle(source: &Path, destination: &Path) -> Result<(), SwitchError> {
    let failed = |error: std::io::Error| SwitchError::Copy(destination.to_owned(), error.kind());
    let fresh = destination.with_extension("new");
    let old = destination.with_extension("old");
    for leftover in [&fresh, &old] {
        if leftover.exists() {
            std::fs::remove_dir_all(leftover).map_err(failed)?;
        }
    }
    copy_tree(source, &fresh, true).map_err(failed)?;
    if destination.exists() {
        std::fs::rename(destination, &old).map_err(failed)?;
    }
    std::fs::rename(&fresh, destination).map_err(failed)?;
    if old.exists() {
        std::fs::remove_dir_all(&old).map_err(failed)?;
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path, top: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    std::fs::set_permissions(to, std::fs::Permissions::from_mode(0o755))?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if top && name == "sources" {
            continue;
        }
        let target = to.join(&name);
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            std::os::unix::fs::symlink(std::fs::read_link(entry.path())?, &target)?;
        } else if kind.is_dir() {
            copy_tree(&entry.path(), &target, false)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
            let mode = entry.metadata()?.permissions().mode() & 0o755;
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(mode))?;
        }
    }
    Ok(())
}

/// Removes the app's saved choice; a missing file is no fault.
pub fn forget_app_choice(link: &Link) {
    let _absent = std::fs::remove_file(link.state.join(APP_CHOICE));
}

pub fn write_unit(file: &Path, text: &str) -> Result<(), SwitchError> {
    let failed = |error: std::io::Error| SwitchError::Unit(file.to_owned(), error.kind());
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(failed)?;
    }
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o644)
        .open(file)
        .map_err(failed)?;
    std::io::Write::write_all(&mut out, text.as_bytes()).map_err(failed)
}

/// `systemctl --user <args>`.
pub async fn systemctl(args: &[&'static str]) -> Result<(), SwitchError> {
    let verb = args.first().copied().unwrap_or("");
    let mut command = Command::new("systemctl");
    command.arg("--user").args(args).kill_on_drop(true);
    let status = tokio::time::timeout(SYSTEMCTL_DEADLINE, command.status())
        .await
        .map_err(|_| SwitchError::Systemctl(verb))?
        .map_err(|_| SwitchError::Systemctl(verb))?;
    if status.success() {
        Ok(())
    } else {
        Err(SwitchError::Systemctl(verb))
    }
}

/// Whether the unit runs now.
pub async fn active() -> bool {
    systemctl(&["is-active", "--quiet", UNIT]).await.is_ok()
}

/// `anima-link ports`, with a change or none; the open ports after it.
pub async fn ports(link: &Link, change: Option<bool>) -> Result<Vec<u16>, SwitchError> {
    let mut command = Command::new(&link.program);
    command
        .arg("ports")
        .arg("-state")
        .arg(&link.state)
        .env_clear()
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    for name in ["HOME", "TMPDIR"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    if let Some(on) = change {
        command.args([if on { "on" } else { "off" }, "5900"]);
    }
    let output = tokio::time::timeout(LINK_DEADLINE, command.output())
        .await
        .map_err(|_| SwitchError::Ports)?
        .map_err(|_| SwitchError::Ports)?;
    if !output.status.success() {
        return Err(SwitchError::Ports);
    }
    open_ports(&output.stdout).ok_or(SwitchError::Ports)
}

/// One message to the notify socket of systemd, a path or an abstract name (`@`).
pub fn notify(message: &[u8]) -> std::io::Result<()> {
    use std::os::linux::net::SocketAddrExt as _;
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::net::{SocketAddr, UnixDatagram};
    let path = std::env::var_os("NOTIFY_SOCKET").ok_or(std::io::ErrorKind::NotFound)?;
    let socket = UnixDatagram::unbound()?;
    let address = match path.as_bytes().strip_prefix(b"@") {
        Some(name) => SocketAddr::from_abstract_name(name)?,
        None => SocketAddr::from_pathname(&path)?,
    };
    socket.send_to_addr(message, &address).map(|_| ())
}
