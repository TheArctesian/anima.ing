//! Fixed Xcode operations against Anima's owned device set (THR-171).
//! Ported command order from Simlock. See the repository third-party notices.

use std::ffi::OsString;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use daemon_core::inventory::mobile::{self, Apple, Probe, State};
use serde::Deserialize;
use tokio::io::AsyncReadExt as _;
use uuid::Uuid;

use super::{PREFIX, SimulatorError, SimulatorSpec, ledger::Entry};
use crate::config::private_file;

const CATALOG_TIMEOUT: Duration = Duration::from_secs(20);
const CREATE_TIMEOUT: Duration = Duration::from_secs(120);
const BOOT_TIMEOUT: Duration = Duration::from_secs(240);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_DEVICES: usize = 256;

#[derive(Debug)]
pub(super) struct Simctl {
    xcrun: PathBuf,
    set: PathBuf,
    identity: (u64, u64),
    owner_home: Option<OsString>,
}

#[derive(Deserialize)]
struct Report {
    devices: std::collections::BTreeMap<String, Vec<Observed>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Observed {
    pub udid: Uuid,
    name: String,
    device_type_identifier: String,
    state: String,
}

impl Simctl {
    pub(super) fn host(set: &Path) -> Result<Self, SimulatorError> {
        Self::at(PathBuf::from("/usr/bin/xcrun"), set)
    }

    pub(super) fn at(xcrun: PathBuf, set: &Path) -> Result<Self, SimulatorError> {
        let identity = directory_identity(set).ok_or(SimulatorError::Storage)?;
        Ok(Self {
            xcrun,
            set: set.to_owned(),
            identity,
            owner_home: std::env::var_os("HOME"),
        })
    }

    pub(super) fn device_set(&self) -> &Path {
        &self.set
    }

    pub(super) async fn inventory(&self) -> Apple {
        let (runtimes, types) = tokio::join!(
            self.run(["list", "runtimes", "-j"], CATALOG_TIMEOUT),
            self.run(["list", "devicetypes", "-j"], CATALOG_TIMEOUT),
        );
        Apple {
            simulator_runtimes: catalogue(runtimes, mobile::simulator_runtimes),
            device_types: catalogue(types, mobile::device_types),
        }
    }

    pub(super) async fn create(
        &self,
        name: &str,
        spec: &SimulatorSpec,
    ) -> Result<Uuid, SimulatorError> {
        let bytes = self
            .run(
                ["create", name, &spec.device_type, &spec.runtime],
                CREATE_TIMEOUT,
            )
            .await?;
        let device = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| text.trim().parse::<Uuid>().ok());
        device
            .filter(|id| !id.is_nil())
            .ok_or(SimulatorError::InvalidResponse)
    }

    pub(super) async fn find(
        &self,
        entry: &Entry,
        expected: Option<Uuid>,
    ) -> Result<Option<Observed>, SimulatorError> {
        let output = self.run(["list", "devices", "-j"], COMMAND_TIMEOUT).await?;
        let report: Report =
            serde_json::from_slice(&output).map_err(|_| SimulatorError::InvalidResponse)?;
        if report.devices.values().map(Vec::len).sum::<usize>() > MAX_DEVICES {
            return Err(SimulatorError::InvalidResponse);
        }
        let mut matched = None;
        let name = entry.name();
        for (runtime, devices) in report.devices {
            for device in devices {
                let might_own = device.name == name || expected == Some(device.udid);
                if !might_own {
                    continue;
                }
                if matched.is_some()
                    || expected.is_some_and(|id| id != device.udid)
                    || !identifies(&device, &name, &runtime, &entry.spec)
                {
                    return Err(SimulatorError::Ownership);
                }
                matched = Some(device);
            }
        }
        Ok(matched)
    }

    pub(super) async fn require_booted(
        &self,
        entry: &Entry,
        device: Uuid,
    ) -> Result<(), SimulatorError> {
        match self.find(entry, Some(device)).await? {
            Some(observed) if observed.state == "Booted" => Ok(()),
            _ => Err(SimulatorError::Ownership),
        }
    }

    pub(super) async fn boot_and_wait(&self, device: Uuid) -> Result<(), SimulatorError> {
        let target = device.to_string();
        // bootstatus can resume the same device if provisioning stopped during its earlier boot.
        self.run(["bootstatus", &target, "-b"], BOOT_TIMEOUT)
            .await?;
        self.run(["listapps", &target], COMMAND_TIMEOUT).await?;
        Ok(())
    }

    pub(super) async fn shutdown_if_owned(
        &self,
        entry: &Entry,
        device: Uuid,
    ) -> Result<(), SimulatorError> {
        let Some(observed) = self.find(entry, Some(device)).await? else {
            return Ok(());
        };
        if observed.state == "Shutdown" {
            return Ok(());
        }
        let result = self
            .run(["shutdown", &device.to_string()], COMMAND_TIMEOUT)
            .await;
        tokio::time::timeout(COMMAND_TIMEOUT, async {
            while let Some(observed) = self.find(entry, Some(device)).await? {
                if observed.state == "Shutdown" {
                    break;
                }
                if let Err(error) = result {
                    return Err(error);
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            Ok(())
        })
        .await
        .map_err(|_| SimulatorError::TimedOut)?
    }

    pub(super) async fn delete_owned(
        &self,
        entry: &Entry,
        device: Uuid,
    ) -> Result<(), SimulatorError> {
        self.shutdown_if_owned(entry, device).await?;
        if self.find(entry, Some(device)).await?.is_none() {
            return Ok(());
        }
        let deletion = self
            .run(["delete", &device.to_string()], COMMAND_TIMEOUT)
            .await;
        if self.find(entry, Some(device)).await?.is_none() {
            return Ok(());
        }
        deletion.and(Err(SimulatorError::Unconfirmed))
    }

    pub(super) async fn run<const N: usize>(
        &self,
        args: [&str; N],
        limit: Duration,
    ) -> Result<Vec<u8>, SimulatorError> {
        if directory_identity(&self.set) != Some(self.identity) {
            return Err(SimulatorError::Ownership);
        }
        let mut process = tokio::process::Command::new(&self.xcrun);
        process
            .args(["simctl", "--set"])
            .arg(&self.set)
            .args(args)
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("LC_ALL", "C")
            .current_dir(&self.set)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        if let Some(home) = &self.owner_home {
            process.env("HOME", home);
        }
        let mut child = process.spawn().map_err(|_| SimulatorError::Tool)?;
        let mut stdout = child
            .stdout
            .take()
            .ok_or(SimulatorError::Tool)?
            .take((mobile::INPUT_LIMIT + 1) as u64);
        tokio::time::timeout(limit, async {
            let mut output = Vec::new();
            stdout
                .read_to_end(&mut output)
                .await
                .map_err(|_| SimulatorError::Tool)?;
            if output.len() > mobile::INPUT_LIMIT {
                return Err(SimulatorError::InvalidResponse);
            }
            let status = child.wait().await.map_err(|_| SimulatorError::Tool)?;
            if !status.success() {
                return Err(SimulatorError::Tool);
            }
            Ok(output)
        })
        .await
        .map_err(|_| SimulatorError::TimedOut)?
    }
}

fn directory_identity(path: &Path) -> Option<(u64, u64)> {
    let metadata = std::fs::symlink_metadata(path).ok()?;
    let owner = rustix::process::geteuid().as_raw();
    (path.is_absolute()
        && metadata.is_dir()
        && !private_file::folder_exposed(metadata.mode(), metadata.uid(), owner))
    .then(|| (metadata.dev(), metadata.ino()))
}

fn identifies(found: &Observed, name: &str, runtime: &str, spec: &SimulatorSpec) -> bool {
    !found.udid.is_nil()
        && found.name.starts_with(PREFIX)
        && found.name == name
        && runtime == spec.runtime
        && found.device_type_identifier == spec.device_type
}

fn catalogue<T>(
    output: Result<Vec<u8>, SimulatorError>,
    parse: impl FnOnce(&[u8]) -> Probe<T>,
) -> Probe<T> {
    match output {
        Ok(bytes) => parse(&bytes),
        Err(SimulatorError::TimedOut) => Probe::Unavailable(State::TimedOut),
        Err(SimulatorError::InvalidResponse) => Probe::Unavailable(State::InvalidOutput),
        Err(_) => Probe::Unavailable(State::Exited),
    }
}
