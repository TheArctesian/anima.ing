//! The container of one job on Linux (PRO-029, PRO-064 to PRO-067): the arguments of a runtime with
//! no root right, made only from the settings of the machine and the checked item. The hub names
//! none of them (K10 Section 3).

use std::path::Path;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::wire::Limits;

/// The label that finds each container of a job, also after a stop of each program (PRO-066).
pub const LABEL: &str = "ing.anima.job";

/// The one path of the computer that a job sees: its own job folder.
pub const WORK: &str = "/work";

/// The fixed steps of the job type, which the job program writes into the job folder.
pub const STEPS: &str = "/work/.anima/steps";

/// Public resolvers, so that the resolver of a job is never a loopback service of the computer
/// (PRO-064).
pub const RESOLVERS: [&str; 2] = ["1.1.1.1", "9.9.9.9"];

/// The network of a job: no address of the computer through its gateway, no loopback, no IPv6.
/// The unit of the job program denies each private range around it (PRO-064); this is the second
/// layer. Measured on `pop-os` (2026-12-05): loopback and the gateway are not reached.
pub const NETWORK: &str = "slirp4netns:allow_host_loopback=false,enable_ipv6=false";

/// The scratch folder of a job, in its memory limit.
const TMP: &str = "/tmp:rw,nosuid,nodev,size=268435456";

/// An image of the machine, named by its digest so that a tag cannot move under a job.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Image(String);

impl TryFrom<String> for Image {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let Some((name, digest)) = text.split_once("@sha256:") else {
            return Err("the image has no digest");
        };
        let name_holds = !name.is_empty()
            && !name.starts_with('-')
            && name.bytes().all(|b| {
                b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/' | b':')
            });
        let digest_holds = digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit());
        if text.len() <= 255 && name_holds && digest_holds {
            Ok(Self(text))
        } else {
            Err("the image is not `name@sha256:<64 hexadecimal characters>`")
        }
    }
}

impl From<Image> for String {
    fn from(image: Image) -> Self {
        image.0
    }
}

impl Image {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The limits that the owner of the machine sets; a job gets the lower of each and the hub's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MachineLimits {
    pub seconds: u64,
    pub memory_bytes: u64,
    pub disk_bytes: u64,
    pub processes: u32,
}

impl Default for MachineLimits {
    fn default() -> Self {
        Self {
            seconds: 6 * 3600,
            memory_bytes: 8 << 30,
            disk_bytes: 40 << 30,
            processes: 2048,
        }
    }
}

/// The limits of one job, after [`lower`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct JobLimits {
    pub seconds: u64,
    pub idle_seconds: u64,
    pub memory_bytes: u64,
    pub disk_bytes: u64,
    pub processes: u32,
}

impl JobLimits {
    /// The limits of a job that the jobs program takes from the daemon, lowered again to the limits
    /// of its own settings: the daemon is a different program (K10 Section 3).
    #[must_use]
    pub fn within(self, machine: &MachineLimits) -> Self {
        Self {
            seconds: self.seconds.min(machine.seconds),
            idle_seconds: self.idle_seconds.min(machine.seconds),
            memory_bytes: self.memory_bytes.min(machine.memory_bytes),
            disk_bytes: self.disk_bytes.min(machine.disk_bytes),
            processes: self.processes.min(machine.processes),
        }
    }
}

/// The machine uses the lower of the limit that the hub gives and its own (K10 Section 3).
#[must_use]
pub fn lower(hub: &Limits, machine: &MachineLimits) -> JobLimits {
    JobLimits {
        seconds: hub.seconds.min(machine.seconds),
        idle_seconds: hub.idle_seconds.min(machine.seconds),
        memory_bytes: hub.memory_bytes.min(machine.memory_bytes),
        disk_bytes: hub.disk_bytes.min(machine.disk_bytes),
        processes: machine.processes,
    }
}

/// The name of the container of an attempt.
#[must_use]
pub fn name(id: Uuid, attempt: u32) -> String {
    format!("anima-job-{}-{attempt}", id.simple())
}

/// What the container of one attempt is made from.
pub struct Container<'a> {
    pub id: Uuid,
    pub attempt: u32,
    pub image: &'a Image,
    /// The job folder of the attempt on the computer.
    pub folder: &'a Path,
    pub limits: &'a JobLimits,
    /// The processors that the job may use at most; the jobs program leaves one to the computer.
    pub processors: u32,
    /// The fixed variables of the steps; never a secret (K10 Section 8).
    pub environment: &'a [(&'static str, String)],
}

/// The arguments of `podman run` for one job. The floor of Section 3.3 of the W2 record: no
/// capability, no new privileges, a read-only root, `--init` so that a stop reaches the job
/// (PRO-066), limits of memory, processes and processors, the user of the jobs inside, one job
/// folder, no socket of an engine (PRO-067), and the network of [`NETWORK`]. The output goes to
/// the jobs program only: the runtime keeps no log of it, so that a job cannot fill the disk of
/// the computer through its output.
#[must_use]
pub fn arguments(container: &Container<'_>) -> Vec<String> {
    let memory = container.limits.memory_bytes.to_string();
    let mut arguments: Vec<String> = [
        "run",
        "--name",
        &name(container.id, container.attempt),
        "--label",
        &format!("{LABEL}={}", container.id),
        "--label",
        &format!("{LABEL}.attempt={}", container.attempt),
        "--pull=never",
        "--log-driver=none",
        "--init",
        "--read-only",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
        "--userns=keep-id",
        "--pids-limit",
        &container.limits.processes.to_string(),
        "--memory",
        &memory,
        "--memory-swap",
        &memory,
        "--cpus",
        &container.processors.to_string(),
        "--network",
        NETWORK,
        "--no-hosts",
        "--tmpfs",
        TMP,
        "--mount",
        &format!(
            "type=bind,source={},destination={WORK}",
            container.folder.display()
        ),
        "--workdir",
        WORK,
        "--stop-timeout",
        "10",
        "--env",
        "HOME=/work/home",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for resolver in RESOLVERS {
        arguments.extend(["--dns".to_owned(), resolver.to_owned()]);
    }
    for (name, value) in container.environment {
        arguments.extend(["--env".to_owned(), format!("{name}={value}")]);
    }
    arguments.extend([
        container.image.as_str().to_owned(),
        "/bin/sh".to_owned(),
        STEPS.to_owned(),
    ]);
    arguments
}
