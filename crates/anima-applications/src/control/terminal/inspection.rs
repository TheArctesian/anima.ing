use std::{io, path::Path, time::Instant};

use serde::Deserialize;

use crate::{
    Paths,
    execution::{Fault, check_socket, files::Store, process},
    forms::is_engine_name,
};

use super::Error;

/// The CLI falls back to the raw JSON of the engine for this format (`.Id` is not a field
/// of its typed value), where a missing key is an error: `Annotations` is left out when it
/// is empty, so it is read with `index`.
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
    r#""cgroup":{{json .HostConfig.Cgroup}},"mounts":{{if .Mounts}}{{json .Mounts}}{{else}}[]{{end}}}"#,
);

/// The paths of `/proc` and `/sys` that the engine masks by default and that a terminal
/// container must still mask (DEF-NEW-systempaths). The engine writes its default list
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
    annotations: Option<serde_json::Map<String, serde_json::Value>>,
    cgroup: String,
    mounts: Vec<Mount>,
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
            && self.network != "host"
            && !self.network.starts_with("container:")
            && matches!(self.ipc.as_str(), "" | "private" | "shareable" | "none")
            && self.security.as_ref().is_none_or(|options| {
                options.iter().all(|option| {
                    matches!(
                        option.as_str(),
                        "no-new-privileges" | "no-new-privileges:true" | "no-new-privileges=true"
                    )
                })
            })
            && self.keeps_system_paths()
            && self
                .annotations
                .as_ref()
                .is_none_or(serde_json::Map::is_empty)
            && self.cgroup.is_empty()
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
                "volume"
                    if mount.driver == "local"
                        && is_engine_name(&mount.name)
                        && mount.name.starts_with(&project_prefix) =>
                {
                    let options = paths.docker(
                        &["volume", "inspect", "--format", "{{json .Options}}"],
                        &[&mount.name],
                    );
                    check_socket(paths)?;
                    let bytes = process::capture_bounded(paths, &options, deadline, 2048)?;
                    let value: serde_json::Value =
                        serde_json::from_slice(&bytes).map_err(|_| Error::Isolation)?;
                    if !value.is_null() && !value.as_object().is_some_and(serde_json::Map::is_empty)
                    {
                        return Err(Error::Isolation);
                    }
                }
                "tmpfs" => {}
                _ => return Err(Error::Isolation),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Inspection;

    /// The part of `FORMAT` that `isolated()` reads, as Docker 29.9.2 printed it for
    /// `docker create postgres:17` with no option.
    const DEFAULT: &str = r#"{"id":"a","name":"/demo-db-1","running":true,"workspace":false,
        "project":"demo","service":"db","image":"postgres:17","user":"","folder":null,
        "config_hash":null,"final_form":null,"isolated":true,"network":"bridge","ipc":"private",
        "security":null,
        "masked":["/proc/acpi","/proc/asound","/proc/interrupts","/proc/kcore","/proc/keys",
            "/proc/latency_stats","/proc/sched_debug","/proc/scsi","/proc/timer_list",
            "/proc/timer_stats","/sys/devices/virtual/powercap","/sys/firmware"],
        "read_only":["/proc/bus","/proc/fs","/proc/irq","/proc/sys","/proc/sysrq-trigger"],
        "annotations":null,"cgroup":"","mounts":[{"Type":"tmpfs","Destination":"/tmp"}]}"#;

    fn inspection(changes: &[(&str, serde_json::Value)]) -> Inspection {
        let mut value: serde_json::Value = serde_json::from_str(DEFAULT).expect("fixture");
        for (field, change) in changes {
            value[*field] = change.clone();
        }
        serde_json::from_value(value).expect("inspection")
    }

    #[test]
    fn def_systempaths_a_container_made_with_no_option_is_isolated() {
        assert!(inspection(&[]).isolated());
        let empty_annotations = serde_json::json!({});
        assert!(inspection(&[("annotations", empty_annotations)]).isolated());
    }

    #[test]
    fn def_systempaths_a_container_with_systempaths_unconfined_is_refused() {
        // Docker 29.9.2, `docker create --security-opt systempaths=unconfined`: the option
        // is not kept in `SecurityOpt`; the engine empties both lists instead.
        let unconfined = inspection(&[
            ("security", serde_json::json!([])),
            ("masked", serde_json::json!([])),
            ("read_only", serde_json::json!([])),
        ]);
        assert!(!unconfined.isolated());
    }

    #[test]
    fn def_systempaths_each_required_path_is_needed() {
        let fixture: serde_json::Value = serde_json::from_str(DEFAULT).expect("fixture");
        for field in ["masked", "read_only"] {
            let paths = fixture[field].as_array().expect("list").clone();
            for missing in &paths {
                let rest: Vec<_> = paths
                    .iter()
                    .filter(|path| *path != missing)
                    .cloned()
                    .collect();
                let isolated = inspection(&[(field, serde_json::Value::Array(rest))]).isolated();
                let optional = matches!(
                    missing.as_str(),
                    Some("/proc/interrupts" | "/sys/devices/virtual/powercap")
                );
                assert_eq!(isolated, optional, "{field} without {missing}");
            }
            assert!(
                !inspection(&[(field, serde_json::Value::Null)]).isolated(),
                "{field}"
            );
        }
    }

    #[test]
    fn def_systempaths_annotations_and_a_shared_cgroup_are_refused() {
        let annotated = serde_json::json!({"run.oci.keep_original_groups": "1"});
        assert!(!inspection(&[("annotations", annotated)]).isolated());
        let shared = serde_json::json!("container:traefik");
        assert!(!inspection(&[("cgroup", shared)]).isolated());
    }

    #[test]
    fn def_systempaths_a_field_that_the_format_does_not_name_is_refused() {
        let mut value: serde_json::Value = serde_json::from_str(DEFAULT).expect("fixture");
        value["masked_paths"] = serde_json::json!([]);
        assert!(serde_json::from_value::<Inspection>(value).is_err());
    }
}
