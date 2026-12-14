use serde::Deserialize;

use super::{Error, Result};

pub(super) const CONTEXT: u32 = 4096;

pub struct Budget {
    pub(super) weights: u64,
    gpu: u64,
    growth: u64,
}

#[derive(Deserialize, PartialEq)]
pub(super) struct Device {
    id: String,
    backend: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Plan {
    pub context_window_tokens: u32,
    pub required_memory_bytes: u64,
    pub device: Device,
    #[serde(default)]
    pub devices: Vec<Device>,
}

impl Budget {
    /// All inputs are bytes. The weight cap covers weights across the memory tiers.
    ///
    /// # Errors
    /// Rejects zero limits or a context allowance that leaves no room for startup.
    pub fn new(weights: u64, gpu: u64, growth: u64) -> Result<Self> {
        if weights == 0 || growth == 0 || growth >= gpu {
            return Err(Error::Usage);
        }
        Ok(Self {
            weights,
            gpu,
            growth,
        })
    }

    /// ICN reports startup peak only. Leave separate room for the growing context.
    pub(super) fn admit(&self, plan: &Plan) -> Result<()> {
        if plan.device.backend != "cuda"
            || plan.device.id.is_empty()
            || !one_device(&plan.device, &plan.devices)
            || plan.context_window_tokens != CONTEXT
            || plan.required_memory_bytes == 0
            || plan.required_memory_bytes > self.gpu - self.growth
        {
            return Err(Error::Budget);
        }
        Ok(())
    }
}

pub(super) fn one_device(primary: &Device, devices: &[Device]) -> bool {
    devices.is_empty() || devices == std::slice::from_ref(primary)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_must_leave_context_room_on_one_cuda_device() {
        let budget = Budget::new(90, 100, 10).unwrap();
        let device = || Device {
            id: "cuda:one".into(),
            backend: "cuda".into(),
        };
        let mut plan = Plan {
            context_window_tokens: CONTEXT,
            required_memory_bytes: 90,
            device: device(),
            devices: vec![device()],
        };
        assert!(budget.admit(&plan).is_ok());
        for wrong in [0, 91, u64::MAX] {
            plan.required_memory_bytes = wrong;
            assert!(budget.admit(&plan).is_err());
        }
        plan.required_memory_bytes = 90;
        plan.devices.push(device());
        assert!(budget.admit(&plan).is_err());
        plan.devices.clear();
        plan.device.backend = "cpu".into();
        assert!(budget.admit(&plan).is_err());
        plan.device = device();
        plan.context_window_tokens = CONTEXT / 2;
        assert!(budget.admit(&plan).is_err());
        assert!(Budget::new(1, 100, 100).is_err());
        assert!(Budget::new(1, 100, 0).is_err());
    }
}
