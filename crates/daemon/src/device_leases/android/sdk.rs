//! Fixed commands against the private AVD home and its owned ADB server.
//! Ported from Simlock. See the repository third-party notices.

mod offers;
mod process;

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use daemon_core::inventory::mobile::{self, Probe};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::process::Command;

use super::{EmulatorError, EmulatorSpec, journal::Scope};
use crate::config::private_file;

pub(super) use process::{EmulatorProcess, PortPair, Ports};

const STEP: Duration = Duration::from_secs(30);
const CREATE: Duration = Duration::from_secs(120);
const OUTPUT: usize = 128 * 1024;

#[derive(Debug)]
pub(super) struct Sdk {
    root: PathBuf,
    java: PathBuf,
    avdmanager: PathBuf,
    emulator: PathBuf,
    adb: PathBuf,
}

impl Sdk {
    pub(super) fn open(root: &Path, java: &Path) -> Result<Self, EmulatorError> {
        if !root.is_absolute() || !java.is_absolute() {
            return Err(EmulatorError::Selection);
        }
        let root = root.canonicalize().map_err(|_| EmulatorError::Selection)?;
        let java = java.canonicalize().map_err(|_| EmulatorError::Selection)?;
        if !java.join("bin/java").is_file() {
            return Err(EmulatorError::Selection);
        }
        Ok(Self {
            avdmanager: tool(&root, "cmdline-tools/latest/bin/avdmanager")?,
            emulator: tool(&root, "emulator/emulator")?,
            adb: tool(&root, "platform-tools/adb")?,
            root,
            java,
        })
    }

    pub(super) fn can_prepare(&self) -> bool {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            matches!(
                crate::readers::mobile::sdk::read(&self.root),
                Probe::Read(images) if images.entries.iter().any(|image| image.path.starts_with("system-images;"))
            )
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        false
    }

    pub(super) async fn require_installed(
        &self,
        scope: &Scope,
        spec: &EmulatorSpec,
    ) -> Result<(), EmulatorError> {
        let folder = spec
            .image
            .split(';')
            .fold(self.root.clone(), |path, part| path.join(part));
        let folder = folder
            .canonicalize()
            .map_err(|_| EmulatorError::Selection)?;
        if !folder.starts_with(&self.root) {
            return Err(EmulatorError::Selection);
        }
        let manifest =
            File::open(folder.join("package.xml")).map_err(|_| EmulatorError::Selection)?;
        let bytes = private_file::read_limited(manifest, mobile::INPUT_LIMIT)
            .map_err(|_| EmulatorError::Selection)?;
        let Probe::Read(images) = mobile::sdk_packages(&[bytes.to_vec()]) else {
            return Err(EmulatorError::Selection);
        };
        if !images.entries.iter().any(|image| image.path == spec.image) {
            return Err(EmulatorError::Selection);
        }
        let result = self
            .run_avdmanager(scope, &["list", "device", "-c"])
            .await?;
        if !result.lines().any(|line| line.trim() == spec.device_type) {
            return Err(EmulatorError::Selection);
        }
        Ok(())
    }

    pub(super) async fn create(
        &self,
        scope: &Scope,
        spec: &EmulatorSpec,
    ) -> Result<(), EmulatorError> {
        let target = scope.device();
        let path = target.to_str().ok_or(EmulatorError::Selection)?;
        let mut process = self.command(scope, &self.avdmanager);
        process.args([
            "create",
            "avd",
            "-n",
            &scope.name,
            "-k",
            &spec.image,
            "-d",
            &spec.device_type,
            "-p",
            path,
        ]);
        run(&mut process, CREATE, Some(b"no\n")).await?;
        Ok(())
    }

    pub(super) async fn delete(&self, scope: &Scope) -> Result<(), EmulatorError> {
        let result = self
            .run_avdmanager(scope, &["delete", "avd", "-n", &scope.name])
            .await;
        if scope.absent()? {
            return Ok(());
        }
        result.and(Err(EmulatorError::Unconfirmed))
    }

    fn command(&self, scope: &Scope, binary: &Path) -> Command {
        let mut command = Command::new(binary);
        command
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("LC_ALL", "C")
            .env("JAVA_HOME", &self.java)
            .env("ANDROID_HOME", &self.root)
            .env("ANDROID_SDK_ROOT", &self.root)
            .env("HOME", &scope.root)
            .env("ANDROID_USER_HOME", &scope.root)
            .env("ANDROID_EMULATOR_HOME", &scope.root)
            .env("ANDROID_AVD_HOME", &scope.avds)
            .current_dir(&scope.root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        command
    }

    async fn run_avdmanager(&self, scope: &Scope, args: &[&str]) -> Result<String, EmulatorError> {
        let mut command = self.command(scope, &self.avdmanager);
        command.args(args);
        run(&mut command, STEP, None).await
    }

    async fn run_adb(
        &self,
        scope: &Scope,
        args: &[&str],
        port: u16,
    ) -> Result<String, EmulatorError> {
        let mut command = self.command(scope, &self.adb);
        command.args(args);
        scoped_adb(&mut command, port);
        run(&mut command, STEP, None).await
    }
}

fn tool(root: &Path, relative: &str) -> Result<PathBuf, EmulatorError> {
    let path = root
        .join(relative)
        .canonicalize()
        .map_err(|_| EmulatorError::Selection)?;
    if !path.is_file() || !path.starts_with(root) {
        return Err(EmulatorError::Selection);
    }
    Ok(path)
}

fn scoped_adb(command: &mut Command, port: u16) {
    command
        .env("ANDROID_ADB_SERVER_PORT", port.to_string())
        .env("ADB_EMU", "0")
        .env("ADB_USB", "0")
        .env("ADB_MDNS", "0")
        .env("ADB_LOCAL_TRANSPORT_MAX_PORT", "1")
        .env("ADB_REJECT_KILL_SERVER", "1");
}

async fn run(
    command: &mut Command,
    timeout: Duration,
    input: Option<&[u8]>,
) -> Result<String, EmulatorError> {
    String::from_utf8(run_bytes::<OUTPUT>(command, timeout, input).await?)
        .map_err(|_| EmulatorError::Tool)
}

async fn run_bytes<const LIMIT: usize>(
    command: &mut Command,
    timeout: Duration,
    input: Option<&[u8]>,
) -> Result<Vec<u8>, EmulatorError> {
    command.stdout(Stdio::piped());
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.spawn().map_err(|_| EmulatorError::Tool)?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or(EmulatorError::Tool)?
        .take((LIMIT + 1) as u64);
    tokio::time::timeout(timeout, async {
        if let Some(words) = input {
            let mut stdin = child.stdin.take().ok_or(EmulatorError::Tool)?;
            stdin
                .write_all(words)
                .await
                .map_err(|_| EmulatorError::Tool)?;
        }
        let mut bytes = vec![];
        stdout
            .read_to_end(&mut bytes)
            .await
            .map_err(|_| EmulatorError::Tool)?;
        if bytes.len() > LIMIT
            || !child
                .wait()
                .await
                .map_err(|_| EmulatorError::Tool)?
                .success()
        {
            return Err(EmulatorError::Tool);
        }
        Ok(bytes)
    })
    .await
    .map_err(|_| EmulatorError::Tool)?
}
