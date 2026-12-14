//! Convert only the enrolled node fields of the native report to K8. Device names,
//! network details and the rest of the local diagnostic report stay on the phone.

use super::{Batch, BatchBattery, BatchInventory, BatchSeries, BatteryState};
use crate::hardware::{Hardware, PowerSource, ThermalState};
use crate::inventory::{Architecture, Inventory, Os, Tool, ToolName, Verdict, is_version};
use crate::points::Kind;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    platform: String,
    schema_version: u32,
    os_version: String,
    physical_memory_bytes: u64,
    available_storage_bytes: Option<u64>,
    charging: String,
    thermal: String,
    battery_percent: Option<u8>,
    app_cpu_percent: Option<f64>,
    proot_version: Option<String>,
}

impl Batch {
    /// Add Android capabilities to a single foreground sample. Leave metrics usable
    /// when native diagnostics are unavailable or from an incompatible plugin.
    pub fn report_android(&mut self, arch: &str, value: serde_json::Value) {
        let Ok(report) = serde_json::from_value::<Report>(value) else {
            return;
        };
        let Some(arch) = Architecture::parse(arch) else {
            return;
        };
        if report.platform != "android"
            || report.schema_version != 1
            || !is_version(&report.os_version)
        {
            return;
        }
        let mut inventory = Inventory::new((arch, Os::Android, report.os_version), &[], None);
        if arch == Architecture::Aarch64
            && let Some(version) = report.proot_version.filter(|v| is_version(v))
        {
            inventory.tools.push(Tool {
                name: ToolName::Proot,
                verdict: Verdict::Usable(version),
            });
        }
        self.inventory = Some(BatchInventory::from(&inventory));
        let (power_source, state) = match report.charging.as_str() {
            "unplugged" => (Some(PowerSource::Battery), BatteryState::Discharging),
            "charging" => (Some(PowerSource::Mains), BatteryState::Charging),
            "full" => (Some(PowerSource::Mains), BatteryState::Full),
            "notCharging" => (Some(PowerSource::Mains), BatteryState::NotCharging),
            _ => (None, BatteryState::Unknown),
        };
        let thermal_state = match report.thermal.as_str() {
            "nominal" => Some(ThermalState::Nominal),
            "fair" | "serious" | "critical" => Some(ThermalState::Throttled),
            _ => None,
        };
        if report.physical_memory_bytes > 0 {
            self.hardware = Hardware {
                system_memory_bytes: report.physical_memory_bytes,
                free_disk_bytes: report.available_storage_bytes,
                power_source,
                thermal_state,
                unified_memory_bytes: None,
                dedicated_memory_bytes: None,
                usable_memory: None,
                cpu_features: vec![],
                backends: vec![],
                operator_active: None,
            }
            .accepted();
        }
        self.android_battery(report.battery_percent, state);
        self.android_cpu(report.app_cpu_percent);
    }

    fn android_cpu(&mut self, percent: Option<f64>) {
        if let Some(percent) = percent.filter(|v| (0.0..=100.0).contains(v))
            && let [point] = self.points.as_mut_slice()
            && point.max.is_none()
            && !self
                .series
                .iter()
                .any(|s| s.kind == Kind::CpuPercent.as_str())
        {
            self.series.push(BatchSeries {
                kind: Kind::CpuPercent.as_str().into(),
                label: None,
                gpu: None,
            });
            point.mean.push(Some(percent));
        }
    }

    fn android_battery(&mut self, percent: Option<u8>, state: BatteryState) {
        if let Some(percent) = percent.filter(|v| *v <= 100)
            && let [point] = self.points.as_mut_slice()
            && point.max.is_none()
            && !self
                .series
                .iter()
                .any(|s| s.kind == Kind::BatteryPercent.as_str())
        {
            let name = String::from("internal");
            self.series.push(BatchSeries {
                kind: Kind::BatteryPercent.as_str().into(),
                label: Some(name.clone()),
                gpu: None,
            });
            point.mean.push(Some(f64::from(percent)));
            self.batteries = Some(vec![BatchBattery {
                name,
                state,
                seconds_left: None,
                health_percent: None,
            }]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{Announcements, BatchPoint};
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn android_proot_is_not_a_desktop_toolchain() {
        let mut batch = Batch::new(Uuid::nil(), [], Announcements::default());
        batch.report_android(
            "aarch64",
            json!({
                "platform":"android", "schemaVersion":1, "osVersion":"13", "charging":"full",
                "thermal":"nominal", "physicalMemoryBytes":1000, "prootVersion":"5.1.107.95"
            }),
        );
        let mut wire = batch.inventory.unwrap();
        let accepted = wire.clone().accepted().unwrap();
        assert_eq!(accepted.tools.len(), 1);
        assert_eq!(accepted.tools[0].name, ToolName::Proot);
        assert_eq!(accepted.tools[0].version(), Some("5.1.107.95"));
        assert_eq!(accepted.build_targets, Vec::<String>::new());
        wire.tools[0].name = "docker".into();
        assert!(wire.accepted().is_none());
    }

    #[test]
    fn enrolled_phone_reports_only_supported_fields() {
        let device = Uuid::nil();
        let now = chrono::DateTime::UNIX_EPOCH;
        let mut batch = Batch::new(device, [], Announcements::default());
        batch.points.push(BatchPoint {
            at: now,
            mean: vec![],
            max: None,
        });
        batch.report_android("aarch64", json!({
            "platform":"android", "schemaVersion":1, "osVersion":"13", "charging":"notCharging",
            "thermal":"serious", "physicalMemoryBytes":8_000_000_000_u64, "availableStorageBytes":1000,
            "batteryPercent":84, "appCpuPercent": 1.25, "network":"private-network"
        }));
        assert_eq!(batch.points[0].mean.last(), Some(&Some(1.25)));
        let mut unsupported = batch.inventory.clone().unwrap();
        unsupported
            .build_targets
            .push("aarch64-unknown-linux-gnu".into());
        assert!(unsupported.accepted().is_none());
        let encoded = serde_json::to_string(&batch).unwrap();
        assert!(!encoded.contains("private-network"));
        let accepted = serde_json::from_str::<Batch>(&encoded)
            .unwrap()
            .check(device, now)
            .unwrap();
        let inventory = accepted.inventory.unwrap();
        assert_eq!(inventory.os, Os::Android);
        assert!(inventory.tools.is_empty() && inventory.build_targets.is_empty());
        let hw = accepted.hardware.unwrap();
        assert_eq!(hw.thermal_state, Some(ThermalState::Throttled));
        assert_eq!(hw.power_source, Some(PowerSource::Mains));
        assert_eq!(hw.free_disk_bytes, Some(1000));
        assert_eq!(accepted.batteries.unwrap()[0].name, "internal");
    }

    #[test]
    fn invalid_or_foreign_reports_leave_the_original_batch_intact() {
        let original = Batch::new(Uuid::nil(), [], Announcements::default());
        for (arch, os, version) in [
            ("arm", "android", "13"),
            ("aarch64", "ios", "18"),
            ("aarch64", "android", "bad version"),
        ] {
            let mut batch = original.clone();
            batch.report_android(
                arch,
                json!({
                    "platform": os, "schemaVersion": 1, "osVersion": version,
                    "charging": "unknown", "thermal": "unknown", "physicalMemoryBytes": 123
                }),
            );
            assert_eq!(batch, original);
        }
    }
}
