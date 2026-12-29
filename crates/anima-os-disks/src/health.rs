//! A read-only SMART health check. Unsupported storage can still be selected.
use crate::{
    command,
    disks::{self, Disk},
};
use serde_json::Value;

#[derive(Clone, Default)]
pub struct Health {
    pub failure: Option<&'static str>,
    pub warning: Option<&'static str>,
}

const UNKNOWN: Health = Health {
    failure: None,
    warning: Some("Drive health unavailable. Check the drive before relying on it."),
};

const FAILED: Health = Health {
    failure: Some(
        "The drive reports a SMART failure or critical warning. Back up its data and choose another drive.",
    ),
    warning: None,
};

pub(crate) fn check(disk: &Disk) -> Health {
    if disk.kind != "disk"
        || disk.ro
        || disk.rm
        || disk.installer_medium()
        || matches!(disk.tran.as_deref(), Some("virtio" | "usb"))
        || !["/dev/sd", "/dev/hd", "/dev/nvme"]
            .iter()
            .any(|prefix| disk.path.starts_with(prefix))
    {
        return Health::default();
    }
    if disks::validate_node(disk).is_err() {
        return UNKNOWN;
    }
    match command::smart_health(&disk.path) {
        Ok((status, bytes)) => assess(status, &bytes),
        Err(_) => UNKNOWN,
    }
}

fn assess(status: u8, bytes: &[u8]) -> Health {
    let Ok(report) = serde_json::from_slice::<Value>(bytes) else {
        return UNKNOWN;
    };
    if failing(status, &report) {
        FAILED
    } else if status != 0 || report["smart_status"]["passed"].as_bool().is_none() {
        UNKNOWN
    } else {
        Health::default()
    }
}

/// The drive itself says that it fails or is about to.
pub(crate) fn failing(status: u8, report: &Value) -> bool {
    let critical = [
        &report["smart_status"]["nvme"]["value"],
        &report["nvme_smart_health_information_log"]["critical_warning"],
    ]
    .iter()
    .any(|field| field.as_u64().is_some_and(|value| value != 0));
    // Bits 3 and 4 indicate current failure and prefail thresholds. Other
    // nonzero statuses can mean unsupported commands or historical errors.
    let verified = report["smartctl"]["exit_status"].as_u64() == Some(u64::from(status));
    report["smart_status"]["passed"].as_bool() == Some(false)
        || critical
        || (verified && status & 0x18 != 0)
}

#[cfg(test)]
mod tests {
    use super::assess;

    #[test]
    fn current_failure_survives_combined_exit_bits_and_nvme_variants() {
        for (status, output) in [
            (12, r#"{"smartctl":{"exit_status":12}}"#),
            (8, r#"{"smart_status":{"passed":false}}"#),
            (0, r#"{"smart_status":{"passed":true,"nvme":{"value":2}}}"#),
            (
                0,
                r#"{"nvme_smart_health_information_log":{"critical_warning":4}}"#,
            ),
        ] {
            assert!(assess(status, output.as_bytes()).failure.is_some());
        }
    }

    #[test]
    fn unavailable_and_historical_evidence_warn_without_excluding() {
        for (status, output) in [
            (127, ""),
            (2, "{}"),
            (64, r#"{"smart_status":{"passed":true}}"#),
        ] {
            let health = assess(status, output.as_bytes());
            assert!(health.failure.is_none() && health.warning.is_some());
        }
        let healthy = assess(0, br#"{"smart_status":{"passed":true}}"#);
        assert!(healthy.failure.is_none() && healthy.warning.is_none());
    }
}
