use std::{io, path::Path, time::Instant};

use serde::Deserialize;

use crate::{
    Paths,
    execution::{Fault, check_socket, files::Store, process},
    forms::is_engine_name,
};

use super::Error;

/// The CLI falls back to the raw JSON of the engine for this format (`.Id` is not a field
/// of its typed value), where a missing key is an error: `Annotations` and `Sysctls` are
/// left out when they are empty, so they are read with `index`. Each other key is read
/// directly, so an engine that does not give it fails the read and the container is refused.
const FORMAT: &str = concat!(
    r#"{{$workspace := false}}{{range $key, $_ := .Config.Labels}}{{if eq $key "ing.anima.workspace"}}{{$workspace = true}}{{end}}{{end}}"#,
    r#"{"id":{{json .Id}},"name":{{json .Name}},"running":{{and .State.Running (not .State.Paused) (not .State.Restarting)}},"#,
    r#""workspace":{{$workspace}},"project":{{json (index .Config.Labels "com.docker.compose.project")}},"#,
    r#""service":{{json (index .Config.Labels "com.docker.compose.service")}},"image":{{json .Config.Image}},"user":{{json .Config.User}},"#,
    r#""folder":{{json (index .Config.Labels "com.docker.compose.project.working_dir")}},"#,
    r#""config_hash":{{json (index .Config.Labels "com.docker.compose.config-hash")}},"#,
    r#""final_form":{{json (index .Config.Labels "com.docker.compose.project.config_files")}},"#,
    r#""isolated":{{and (not .HostConfig.Privileged) (not .HostConfig.CapAdd) (not .HostConfig.Devices) (not .HostConfig.DeviceRequests)"#,
    r#" (not .HostConfig.DeviceCgroupRules) (not .HostConfig.VolumesFrom)"#,
    r#" (eq .HostConfig.PidMode "") (eq .HostConfig.UTSMode "") (eq .HostConfig.UsernsMode "")}},"#,
    r#""network":{{json .HostConfig.NetworkMode}},"ipc":{{json .HostConfig.IpcMode}},"#,
    r#""security":{{json .HostConfig.SecurityOpt}},"masked":{{json .HostConfig.MaskedPaths}},"#,
    r#""read_only":{{json .HostConfig.ReadonlyPaths}},"annotations":{{json (index .HostConfig "Annotations")}},"#,
    r#""cgroup":{{json .HostConfig.Cgroup}},"cgroupns":{{json .HostConfig.CgroupnsMode}},"#,
    r#""cgroup_parent":{{json .HostConfig.CgroupParent}},"runtime":{{json .HostConfig.Runtime}},"#,
    r#""sysctls":{{json (index .HostConfig "Sysctls")}},"ulimits":{{json .HostConfig.Ulimits}},"#,
    r#""oom_score_adj":{{json .HostConfig.OomScoreAdj}},"#,
    r#""networks":{{json .NetworkSettings.Networks}},"#,
    r#""mounts":{{if .Mounts}}{{json .Mounts}}{{else}}[]{{end}}}"#,
);

/// The paths of `/proc` and `/sys` that the engine masks by default and that a terminal
/// container must still mask (DEF-020). The engine writes its default list
/// into `HostConfig.MaskedPaths` when it creates the container, and keeps it there after
/// an upgrade of the engine, so this is the list of moby `oci/defaults.go` without its two
/// latest additions. Docker 29 also masks `/proc/interrupts` and
/// `/sys/devices/virtual/powercap`; both only leak readings, so a container that an older
/// engine made without them is still accepted.
const MASKED: [&str; 10] = [
    "/proc/acpi",
    "/proc/asound",
    "/proc/kcore",
    "/proc/keys",
    "/proc/latency_stats",
    "/proc/sched_debug",
    "/proc/scsi",
    "/proc/timer_list",
    "/proc/timer_stats",
    "/sys/firmware",
];

/// The paths that the engine mounts read-only by default: the whole default list.
/// A writable `/proc/sys` (`kernel/core_pattern`) or `/proc/sysrq-trigger` is the
/// root user of the machine (`--security-opt systempaths=unconfined` empties both lists).
const READ_ONLY: [&str; 5] = [
    "/proc/bus",
    "/proc/fs",
    "/proc/irq",
    "/proc/sys",
    "/proc/sysrq-trigger",
];

/// The read of a volume: a `local` volume with driver options can mount any folder of the
/// machine (`o=bind,device=/`), and the inspection of the container shows it as a plain
/// `local` volume, so the options are read from the volume itself.
const VOLUME_FORMAT: &str =
    r#"{"driver":{{json .Driver}},"options":{{json .Options}},"labels":{{json .Labels}}}"#;

/// The read of a network that the container joins. A network of the Compose project with
/// driver options can route the container to the machine (`gateway_mode_ipv4=routed`), and
/// the default `bridge` network reaches each container that is not in a project.
const NETWORK_FORMAT: &str = concat!(
    r#"{"name":{{json .Name}},"driver":{{json .Driver}},"options":{{json .Options}},"#,
    r#""project":{{json (index .Labels "com.docker.compose.project")}}}"#,
);

type Object = serde_json::Map<String, serde_json::Value>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Inspection {
    pub id: String,
    pub name: String,
    pub running: bool,
    pub workspace: bool,
    pub project: Option<String>,
    pub service: Option<String>,
    pub image: String,
    pub user: String,
    pub folder: Option<String>,
    pub final_form: Option<String>,
    pub config_hash: Option<String>,
    isolated: bool,
    network: String,
    ipc: String,
    security: Option<Vec<String>>,
    masked: Option<Vec<String>>,
    read_only: Option<Vec<String>>,
    annotations: Option<Object>,
    cgroup: String,
    cgroupns: String,
    cgroup_parent: String,
    runtime: String,
    sysctls: Option<Object>,
    ulimits: Option<Vec<serde_json::Value>>,
    oom_score_adj: i64,
    networks: Option<Object>,
    mounts: Vec<Mount>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Network {
    name: String,
    driver: String,
    /// A `Value`, not an `Option`, so that a read without the key is refused.
    options: serde_json::Value,
    project: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Volume {
    driver: String,
    /// A `Value`, not an `Option`, so that a read without the key is refused.
    options: serde_json::Value,
    labels: serde_json::Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Mount {
    #[serde(rename = "Type")]
    kind: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    driver: String,
}

pub(super) fn read(paths: &Paths, id: &str, deadline: Instant) -> Result<Inspection, Fault> {
    check_socket(paths)?;
    let command = paths.docker(&["container", "inspect", "--format", FORMAT], &[id]);
    let bytes = process::capture_bounded(paths, &command, deadline, 32 * 1024)?;
    serde_json::from_slice(&bytes).map_err(|_| Fault::Process(io::ErrorKind::InvalidData))
}

impl Inspection {
    pub(super) fn isolated(&self) -> bool {
        self.isolated
            && self.shares_no_namespace()
            && self.security.as_ref().is_none_or(|options| {
                options.iter().all(|option| {
                    matches!(
                        option.as_str(),
                        "no-new-privileges" | "no-new-privileges:true" | "no-new-privileges=true"
                    )
                })
            })
            && self.keeps_system_paths()
            && self.keeps_engine_limits()
    }

    /// Whether the network, IPC and cgroup namespaces are the container's own. The other
    /// namespaces are in the `isolated` part of `FORMAT`.
    fn shares_no_namespace(&self) -> bool {
        self.network != "host"
            && !self.network.starts_with("container:")
            && matches!(self.ipc.as_str(), "" | "private" | "shareable" | "none")
            && matches!(self.cgroupns.as_str(), "" | "private")
            && self.cgroup.is_empty()
    }

    /// Whether the container runs with the default runtime and the limits of the engine:
    /// no annotation for the runtime, no sysctl, no ulimit, no cgroup parent of its own and
    /// no lower score for the OOM killer (DEF-020).
    fn keeps_engine_limits(&self) -> bool {
        self.runtime == "runc"
            && self.annotations.as_ref().is_none_or(Object::is_empty)
            && self.sysctls.as_ref().is_none_or(Object::is_empty)
            && self.ulimits.as_ref().is_none_or(Vec::is_empty)
            && self.cgroup_parent.is_empty()
            && self.oom_score_adj >= 0
    }

    /// Whether the engine still masks and mounts read-only the default paths of `/proc`
    /// and `/sys`. An absent list is refused: each engine that the terminal reaches
    /// writes both lists when it creates a container that is not privileged.
    fn keeps_system_paths(&self) -> bool {
        let holds = |list: Option<&Vec<String>>, required: &[&str]| {
            list.is_some_and(|paths| {
                required
                    .iter()
                    .all(|path| paths.iter().any(|seen| seen == path))
            })
        };
        holds(self.masked.as_ref(), &MASKED) && holds(self.read_only.as_ref(), &READ_ONLY)
    }

    pub(super) fn check_mounts(
        &self,
        store: &Store<'_>,
        paths: &Paths,
        (root, deadline): (&str, Instant),
    ) -> Result<(), Error> {
        let project_prefix = format!("{}_", self.project.as_deref().ok_or(Error::Target)?);
        for mount in &self.mounts {
            match mount.kind.as_str() {
                "bind" if Path::new(&mount.source).parent() == Some(Path::new(root)) => {
                    store.existing_bind(&mount.source)?;
                }
                "volume" if mount.driver == "local" && is_engine_name(&mount.name) => {
                    let command = paths.docker(
                        &["volume", "inspect", "--format", VOLUME_FORMAT],
                        &[&mount.name],
                    );
                    check_socket(paths)?;
                    let bytes = process::capture_bounded(paths, &command, deadline, 2048)?;
                    if !plain_volume(&bytes, mount.name.starts_with(&project_prefix)) {
                        return Err(Error::Isolation);
                    }
                }
                "tmpfs" => {}
                _ => return Err(Error::Isolation),
            }
        }
        Ok(())
    }

    pub(super) fn check_networks(&self, paths: &Paths, deadline: Instant) -> Result<(), Error> {
        for name in self.networks.iter().flat_map(Object::keys) {
            let command =
                paths.docker(&["network", "inspect", "--format", NETWORK_FORMAT], &[name]);
            check_socket(paths)?;
            let bytes = process::capture_bounded(paths, &command, deadline, 2048)?;
            if !permitted_network(&bytes, name, self.project.as_deref()) {
                return Err(Error::Isolation);
            }
        }
        Ok(())
    }
}

/// Whether the read of a network (`NETWORK_FORMAT`) that the container joins as `name` is
/// `none`, the default `bridge` for a container with no Compose project, or a `bridge`
/// network with no driver option of the Compose project of the container.
fn permitted_network(read: &[u8], name: &str, project: Option<&str>) -> bool {
    serde_json::from_slice::<Network>(read).is_ok_and(|network| {
        let no_options =
            network.options.is_null() || network.options.as_object().is_some_and(Object::is_empty);
        network.name == name
            && match (network.name.as_str(), network.driver.as_str()) {
                ("none", "null") => true,
                ("bridge", "bridge") => project.is_none(),
                (_, "bridge") => {
                    no_options && project.is_some_and(|project| network.project == project)
                }
                _ => false,
            }
    })
}

/// Whether the read of a volume (`VOLUME_FORMAT`) is a `local` volume with no driver option
/// that is of the Compose project of the container, or that the engine made for a `VOLUME`
/// of the image (the label `com.docker.volume.anonymous`).
fn plain_volume(read: &[u8], of_project: bool) -> bool {
    serde_json::from_slice::<Volume>(read).is_ok_and(|volume| {
        let no_options =
            volume.options.is_null() || volume.options.as_object().is_some_and(Object::is_empty);
        let anonymous = volume
            .labels
            .as_object()
            .is_some_and(|labels| labels.contains_key("com.docker.volume.anonymous"));
        volume.driver == "local" && no_options && (of_project || anonymous)
    })
}

#[cfg(test)]
mod tests;
