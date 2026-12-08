//! Packaged sandbox policy and the transient unit that enforces it.
use super::{
    super::{Error, Result},
    store,
};
use serde::Deserialize;
use serde_json::Value;
use std::{fs, path::Path};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Sandbox {
    schema: u32,
    root_directory: String,
    path: String,
    rootlesskit: String,
    certificates: String,
    worker_user: String,
}

impl Sandbox {
    pub(super) fn load() -> Result<(Self, Value)> {
        let sandbox: Sandbox = packaged("/etc/anima/build-sandbox.json")?;
        let toolchain: Value = packaged("/etc/anima/build-toolchain.json")?;
        if sandbox.schema != 1 || sandbox.worker_user != "anima-builder" || toolchain["schema"] != 1
        {
            return Err(Error::Refused(
                "The packaged builder configuration is incompatible.",
            ));
        }
        Ok((sandbox, toolchain))
    }
}
fn packaged<T: serde::de::DeserializeOwned>(path: &str) -> Result<T> {
    // NixOS publishes /etc configuration as symlinks into its immutable store.
    // Mutable attempt receipts still use the strict no-symlink reader directly.
    let target = fs::canonicalize(path)?;
    if !target.starts_with("/nix/store") {
        return Err(Error::Refused(
            "The build configuration is not from the packaged system.",
        ));
    }
    store::read(&target)
}

/// The setuid ID-map helpers `RootlessKit` runs; the sandbox root holds empty files at both paths.
const WRAPPERS: &str = "/run/wrappers/bin/newuidmap /run/wrappers/bin/newgidmap";

/// Private, link-local and multicast ranges, and the host itself: slirp4netns connects from the
/// host, so a guest connection to `0.0.0.0` or loopback would reach host loopback services.
const DENIED_DESTINATIONS: &str = "10.0.0.0/8 100.64.0.0/10 169.254.0.0/16 172.16.0.0/12 \
    192.168.0.0/16 fc00::/7 fe80::/10 224.0.0.0/4 ff00::/8 \
    127.0.0.0/8 0.0.0.0/8 ::1/128 ::/128 ::ffff:0:0/96";

/// The confinement of every build unit; [`Sandbox::properties`] adds the per-attempt values.
// Per-file /proc masks prevent RootlessKit from mounting procfs for its
// PID namespace. Host privilege stays with the unprivileged builder UID;
// runc applies kernel-control masks inside each build container.
const CONFINEMENT: &[&str] = &[
    "User=anima-builder",
    "Group=anima-builder",
    "Slice=anima-agents.slice",
    "MemorySwapMax=0",
    "CPUWeight=10",
    "IOWeight=10",
    "Nice=15",
    "IOSchedulingClass=idle",
    "OOMScoreAdjust=500",
    "TimeoutStopSec=20",
    "KillMode=control-group",
    "StandardOutput=null",
    "StandardError=null",
    "UMask=0077",
    "WorkingDirectory=/work",
    "MountAPIVFS=true",
    "ProtectSystem=strict",
    "ProtectHome=true",
    "ProtectControlGroups=true",
    "ProtectKernelTunables=false",
    "ProtectKernelModules=true",
    "PrivateDevices=true",
    "PrivateTmp=true",
    "ReadWritePaths=/work",
    "DeviceAllow=/dev/net/tun rw",
];

impl Sandbox {
    fn properties(&self, attempt: &store::Attempt, context: &Path) -> Vec<String> {
        let resources = attempt.resources;
        let base = store::base(attempt.id);
        let (work, request) = (base.join("work"), base.join("request.json"));
        let mut properties: Vec<String> = CONFINEMENT.iter().map(|&line| line.into()).collect();
        properties.extend([
            format!("MemoryMax={}", resources.memory_bytes),
            format!(
                "CPUQuota={}.{}%",
                resources.cpu_millis / 10,
                resources.cpu_millis % 10
            ),
            format!("TasksMax={}", resources.tasks),
            format!(
                "RuntimeMaxSec={}",
                attempt.seconds.get().min(store::MAX_SECONDS)
            ),
            format!("RootDirectory={}", self.root_directory),
            format!("BindPaths={}:/work /dev/net/tun", work.display()),
            // RootlessKit needs only the two setuid ID-map wrappers, never sudo, su or passwd.
            format!(
                "BindReadOnlyPaths=/nix/store {WRAPPERS} /etc/passwd /etc/group /etc/subuid /etc/subgid {}:/source {}:/etc/anima/build-request.json",
                context.display(),
                request.display()
            ),
            format!("IPAddressDeny={DENIED_DESTINATIONS}"),
        ]);
        properties
    }

    pub(super) fn arguments(
        &self,
        attempt: &store::Attempt,
        context: &Path,
    ) -> Result<Vec<String>> {
        let id = attempt.id;
        let binary = std::env::current_exe()?;
        let mut arguments = vec![
            format!("--unit={}", store::unit(id)),
            "--service-type=exec".into(),
            "--quiet".into(),
        ];
        for property in self.properties(attempt, context) {
            arguments.push(format!("--property={property}"));
        }
        for (key, value) in [
            ("PATH", self.path.as_str()),
            ("HOME", "/work/home"),
            ("XDG_CACHE_HOME", "/work/cache"),
            ("XDG_RUNTIME_DIR", "/work/run"),
            ("SSL_CERT_FILE", self.certificates.as_str()),
        ] {
            arguments.push(format!("--setenv={key}={value}"));
        }
        arguments.extend([
            "--".into(),
            self.rootlesskit.clone(),
            "--state-dir=/work/rootlesskit".into(),
            "--net=slirp4netns".into(),
            // Keep virtual DNS outside the private-destination deny ranges.
            "--cidr=192.0.2.0/24".into(),
            "--disable-host-loopback".into(),
            "--copy-up=/etc".into(),
            "--copy-up=/run".into(),
            "--pidns".into(),
            text(&binary)?.into(),
            "build-worker".into(),
        ]);
        Ok(arguments)
    }
}

fn text(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or(Error::Refused("The build path is invalid."))
}

#[cfg(test)]
mod tests;
