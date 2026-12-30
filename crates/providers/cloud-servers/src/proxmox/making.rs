//! The steps from the clone of a template to a virtual machine that takes the install.

use serde::{Deserialize, Serialize};

use super::{
    Proxmox,
    guest::{Config, text},
};
use crate::{Followed, Method, ProviderError, Size};

/// What to do next. The hub stores it as text, and can ask for the same step again after a crash,
/// so each step looks at the virtual machine before it changes it.
#[derive(Serialize, Deserialize)]
#[serde(tag = "stage", rename_all = "snake_case")]
pub enum Stage {
    /// Wait for the clone.
    Clone {
        task: String,
        #[serde(with = "SizeText")]
        size: Size,
    },
    Configure {
        #[serde(with = "SizeText")]
        size: Size,
    },
    Grow {
        disk_gb: u32,
    },
    /// Wait for the larger disk.
    Grown {
        task: String,
    },
    Start,
    /// Wait for the start.
    Started {
        task: String,
    },
    /// Wait for the guest agent.
    Agent,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Size")]
struct SizeText {
    cores: u32,
    memory_mb: u32,
    disk_gb: u32,
}

impl Stage {
    pub fn text(&self) -> Result<String, ProviderError> {
        serde_json::to_string(self).map_err(|_| ProviderError::Unexpected)
    }

    pub fn read(follow: &str) -> Result<Self, ProviderError> {
        serde_json::from_str(follow).map_err(|_| ProviderError::Unexpected)
    }
}

impl Proxmox<'_> {
    pub(super) async fn step(&self, id: &str, stage: Stage) -> Result<Followed, ProviderError> {
        let next = match stage {
            Stage::Clone { task, size } => {
                let done = self.api.is_done(&task).await?;
                either(done, Stage::Configure { size }, Stage::Clone { task, size })
            }
            Stage::Configure { size } => {
                self.configure(&self.path_of(id).await?, size).await?;
                Stage::Grow {
                    disk_gb: size.disk_gb,
                }
            }
            Stage::Grow { disk_gb } => self.grow(&self.path_of(id).await?, disk_gb).await?,
            Stage::Grown { task } => {
                let done = self.api.is_done(&task).await?;
                either(done, Stage::Start, Stage::Grown { task })
            }
            Stage::Start => self.start(&self.path_of(id).await?).await?,
            Stage::Started { task } => self.started(id, task).await?,
            Stage::Agent => {
                if self.agent_answers(&self.path_of(id).await?).await? {
                    return Ok(Followed::WantsInstall);
                }
                Stage::Agent
            }
        };
        Ok(Followed::Wait(next.text()?))
    }

    pub(super) async fn path_of(&self, id: &str) -> Result<String, ProviderError> {
        let guest = self.guest(id).await?;
        guest.ok_or(ProviderError::NotFound)?.path()
    }

    async fn configure(&self, path: &str, size: Size) -> Result<(), ProviderError> {
        let cores = size.cores.to_string();
        let memory = size.memory_mb.to_string();
        let form = [
            ("sockets", "1"),
            ("cores", cores.as_str()),
            ("memory", memory.as_str()),
            ("agent", "1"),
            ("ipconfig0", "ip=dhcp"),
            // Limits of the template that a smaller size would break.
            ("delete", "balloon,vcpus"),
        ];
        let path = format!("{path}/config");
        self.api.change(Method::Put, &path, &form).await
    }

    async fn grow(&self, path: &str, disk_gb: u32) -> Result<Stage, ProviderError> {
        let config: Config = self.api.get(&format!("{path}/config")).await?;
        let (disk, megabytes) = boot_disk(&config).ok_or_else(|| {
            ProviderError::Refused("Anima cannot find the boot disk of the template.".to_owned())
        })?;
        if u64::from(disk_gb) * 1024 <= megabytes {
            return Ok(Stage::Start);
        }
        // The whole size and not what to add: a second call then changes nothing.
        let size = format!("{disk_gb}G");
        let path = format!("{path}/resize");
        let form = [("disk", disk.as_str()), ("size", size.as_str())];
        // Releases before Proxmox VE 8 do it at once and give no task.
        let task: Option<String> = self.api.change(Method::Put, &path, &form).await?;
        Ok(task.map_or(Stage::Start, |task| Stage::Grown { task }))
    }

    async fn start(&self, path: &str) -> Result<Stage, ProviderError> {
        if self.is_running(path).await? {
            return Ok(Stage::Agent);
        }
        let start = format!("{path}/status/start");
        let task = self.api.task(Method::Post, &start, &[]).await?;
        Ok(Stage::Started { task })
    }

    async fn started(&self, id: &str, task: String) -> Result<Stage, ProviderError> {
        match self.api.is_done(&task).await {
            Ok(true) => Ok(Stage::Agent),
            Ok(false) => Ok(Stage::Started { task }),
            // A start that was asked twice fails the second time, and the VM runs.
            Err(ProviderError::Refused(words)) => {
                if self.is_running(&self.path_of(id).await?).await? {
                    Ok(Stage::Agent)
                } else {
                    Err(ProviderError::Refused(words))
                }
            }
            Err(error) => Err(error),
        }
    }

    async fn agent_answers(&self, path: &str) -> Result<bool, ProviderError> {
        if !self.is_running(path).await? {
            return Ok(false);
        }
        let ping = format!("{path}/agent/ping");
        let answer = (self.api).change::<serde_json::Value>(Method::Post, &ping, &[]);
        match answer.await {
            Ok(_) => Ok(true),
            // The system still starts, and Proxmox calls that a refusal.
            Err(ProviderError::Refused(_) | ProviderError::Busy | ProviderError::Unavailable) => {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }
}

fn either(done: bool, next: Stage, same: Stage) -> Stage {
    if done { next } else { same }
}

/// The disk that it boots from, and its size in megabytes.
fn boot_disk(config: &Config) -> Option<(String, u64)> {
    let value = |key: &str| config.get(key).map_or_default(text);
    let boot = value("boot");
    let order = (boot.split(',').find_map(|one| one.strip_prefix("order="))).unwrap_or_default();
    let old = value("bootdisk");
    let usual = ["scsi0", "virtio0", "sata0", "ide0"];
    order
        .split(';')
        .chain([old.as_str()])
        .chain(usual)
        .find_map(|key| Some((key.to_owned(), disk_size(key, &value(key))?)))
}

/// `None` for a CD drive, for the cloud-init drive and for what is no disk.
fn disk_size(key: &str, drive: &str) -> Option<u64> {
    let is_disk = ["scsi", "virtio", "sata", "ide"].iter().any(|bus| {
        (key.strip_prefix(bus))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    });
    if !is_disk || drive.contains("media=cdrom") || drive.contains("cloudinit") {
        return None;
    }
    let size = drive
        .split(',')
        .find_map(|part| part.strip_prefix("size="))?;
    let digits = size.trim_end_matches(['K', 'M', 'G', 'T']);
    let number: u64 = digits.parse().ok()?;
    Some(match &size[digits.len()..] {
        "T" => number.checked_mul(1024 * 1024)?,
        "G" => number.checked_mul(1024)?,
        "M" => number,
        "K" => number.div_ceil(1024),
        "" => number.div_ceil(1024 * 1024),
        _ => return None,
    })
}
