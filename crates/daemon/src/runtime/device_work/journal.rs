//! Keep the exact job receipt before acknowledging authority or starting a simulator effect.

use std::path::PathBuf;

use daemon_core::wire::{
    DeviceParameters, DeviceReport, Held, HostWork, WorkKind, WorkState, WorkType,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::HubTarget;
use crate::config::{home::Home, private_file};

const NAME: &str = "device-work.json";
const MAX_BYTES: usize = 16 * 1024;

#[derive(Clone)]
pub(super) struct Journal {
    directory: PathBuf,
    device: Uuid,
    origin: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    device: Uuid,
    origin: String,
    work: Option<Work>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Work {
    pub(super) id: Uuid,
    pub(super) attempt: u32,
    pub(super) kind: WorkType,
    parameters: Value,
    pub(super) complete: Option<Completed>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Completed {
    pub(super) state: WorkState,
    pub(super) device: DeviceReport,
}

impl Journal {
    pub(super) fn open(home: &Home, target: &HubTarget) -> Self {
        Self {
            directory: home.dir().to_owned(),
            device: target.device,
            origin: target.origin.as_text(),
        }
    }

    pub(super) fn load(&self) -> Result<Option<Work>, ()> {
        let Some(bytes) =
            private_file::read_within(&self.directory.join(NAME), MAX_BYTES).map_err(|_| ())?
        else {
            return Ok(None);
        };
        let saved: Saved = serde_json::from_slice(&bytes).map_err(|_| ())?;
        if let Some(work) = saved.work {
            if saved.device != self.device
                || saved.origin != self.origin
                || work.id.is_nil()
                || work.attempt == 0
                || work.parameters().is_none()
                || work.complete.as_ref().is_some_and(|report| {
                    !report.state.is_final()
                        || !report.device.fits(work.kind, report.state)
                        || work
                            .parameters()
                            .is_none_or(|item| item.scope() != report.device.scope())
                })
            {
                return Err(());
            }
            return Ok(Some(work));
        }
        Ok(None)
    }

    pub(super) fn save(&self, work: Option<&Work>) -> Result<(), ()> {
        #[derive(Serialize)]
        struct Receipt<'a> {
            device: Uuid,
            origin: &'a str,
            work: Option<&'a Work>,
        }
        let bytes = serde_json::to_vec(&Receipt {
            device: self.device,
            origin: &self.origin,
            work,
        })
        .map_err(|_| ())?;
        if bytes.len() > MAX_BYTES {
            return Err(());
        }
        private_file::write(&self.directory, NAME, &bytes).map_err(|_| ())
    }
}

impl Work {
    pub(super) fn claimed(value: Value) -> Option<Self> {
        let item: HostWork = serde_json::from_value(value).ok()?;
        if item.kind != WorkKind::Host
            || item.id.is_nil()
            || item.attempt == 0
            || item.project.is_some()
            || !item.secrets.is_empty()
            || !(1..=600).contains(&item.limits.seconds)
            || item.lease.until <= chrono::Utc::now()
        {
            return None;
        }
        DeviceParameters::decode(item.work_type, &item.parameters).ok()?;
        Some(Self {
            id: item.id,
            attempt: item.attempt,
            kind: item.work_type,
            parameters: item.parameters,
            complete: None,
        })
    }

    pub(super) fn parameters(&self) -> Option<DeviceParameters> {
        DeviceParameters::decode(self.kind, &self.parameters).ok()
    }

    pub(super) fn held(&self) -> Held {
        Held {
            id: self.id,
            attempt: self.attempt,
        }
    }
}

#[cfg(test)]
mod tests;
