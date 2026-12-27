use super::{Command, Duration, LinkError, Stdio};
use sha2::{Digest, Sha256};
use tokio::net::UnixStream as Channel;
const SOCKET: &str = "/var/run/anima-exit/control";
// The program folder can be closed to the operator on macOS, so its service file stands for it.
const INSTALLED: &str = if cfg!(target_os = "macos") {
    "/Library/LaunchDaemons/ing.anima.exit.plist"
} else {
    "/usr/lib/anima-exit"
};
const ROUTER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/router"));
const ARCHIVE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/archive"));
const BUNDLE: &str = include_str!(concat!(env!("OUT_DIR"), "/bundle"));
const INSTALL: &str = include_str!("../../../../../../deploy/exits/install.sh");

pub(super) fn installed() -> bool {
    std::path::Path::new(SOCKET).exists()
}

// Anima OS and builds without the embedded service keep the service that they have.
pub(super) fn replaceable() -> bool {
    !ROUTER.is_empty() && std::path::Path::new(INSTALLED).exists()
}

// The files go away also when the caller stops waiting for the prompt.
struct Staged(String);

impl Drop for Staged {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) async fn install() -> Result<(), LinkError> {
    if ROUTER.is_empty() {
        return Err(LinkError::NotCarried);
    }
    let dir = Staged(format!("/tmp/anima-exit-{}", uuid::Uuid::now_v7()));
    let script = tokio::task::spawn_blocking({
        let path = dir.0.clone();
        move || stage(&path)
    })
    .await
    .map_err(|_| LinkError::Failed)?;
    let result = match script {
        Ok(text) => authorize(text).await,
        Err(_) => Err(LinkError::Failed),
    };
    drop(dir);
    result?;
    for _ in 0..50 {
        if super::adapter::current().await {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err(LinkError::NoAnswer)
}

fn hash(data: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut result = String::new();
    for byte in Sha256::digest(data) {
        let _ = write!(result, "{byte:02x}");
    }
    result
}

fn stage(path: &str) -> std::io::Result<String> {
    use std::{fs, os::unix::fs::DirBuilderExt};
    fs::DirBuilder::new().mode(0o700).create(path)?;
    fs::write(format!("{path}/router"), ROUTER)?;
    fs::write(format!("{path}/archive"), ARCHIVE)?;
    Ok(format!(
        "source={path}\noperator={}\nbundle={BUNDLE}\nrouter_hash={}\narchive_hash={}\n{INSTALL}",
        nix::unistd::getuid(),
        hash(ROUTER),
        hash(ARCHIVE)
    ))
}

async fn authorize(script: String) -> Result<(), LinkError> {
    let mut cmd = if cfg!(target_os = "macos") {
        let mut mac = Command::new("/usr/bin/osascript");
        mac.args([
            "-e",
            "on run argv\ndo shell script (item 1 of argv) with administrator privileges\nend run",
        ]);
        mac
    } else {
        let mut linux = Command::new("/usr/bin/pkexec");
        linux.args(["/bin/sh", "-c"]);
        linux
    };
    let status = cmd
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .status()
        .await
        .map_err(|_| LinkError::Failed)?;
    status.success().then_some(()).ok_or(LinkError::Failed)
}

pub(super) async fn channel() -> Result<Channel, LinkError> {
    let stream = Channel::connect(SOCKET)
        .await
        .map_err(|_| LinkError::NoAnswer)?;
    if stream.peer_cred().map_err(|_| LinkError::Failed)?.uid() != 0 {
        return Err(LinkError::Failed);
    }
    Ok(stream)
}
