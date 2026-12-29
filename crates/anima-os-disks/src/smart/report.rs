//! The parts of smartctl's JSON report that decide a drive's condition.
use super::{Reading, selftest};
use crate::{
    condition::{Condition, Health},
    health,
};
use serde_json::Value;

const COMMAND_FAILED: u8 = 0b0000_0111;
const PAST_THRESHOLD: u8 = 0b0010_0000;
/// The critical warning of an `NVMe` drive for temperature alone, which passes when the drive cools.
const HOT: u64 = 0b0000_0010;
const WORN_PERCENT: u64 = 90;
/// ATA attributes that count sectors: reallocated, pending and uncorrectable.
const SECTORS: [u64; 3] = [5, 197, 198];

pub fn read(status: u8, report: &Value) -> Reading {
    let wear_percent = wear(report);
    let condition = own_verdict(status, report)
        .or_worse(warnings(status, report))
        .or_worse(watch(
            wear_percent.is_some_and(|worn| worn >= WORN_PERCENT),
            "worn",
        ))
        .or_worse(watch(selftest::failed(status, report), "self-test-failed"));
    Reading {
        condition,
        temperature: report["temperature"]["current"].as_i64(),
        wear_percent,
        last_test: selftest::latest(report),
    }
}

fn watch(wanted: bool, reason: &str) -> Condition {
    if wanted {
        Condition::new(Health::Watch, reason)
    } else {
        Condition::good()
    }
}

fn own_verdict(status: u8, report: &Value) -> Condition {
    if critical_warning(report) == Some(HOT) {
        return Condition::new(Health::Watch, "too-hot");
    }
    if health::failing(status, report) {
        return Condition::new(Health::Replace, "smart-failed");
    }
    if report["smartctl"]["exit_status"].as_u64() != Some(u64::from(status)) {
        return Condition::unknown("unreadable");
    }
    match report["smart_status"]["passed"].as_bool() {
        None => Condition::unknown("not-supported"),
        Some(_) if status & COMMAND_FAILED != 0 => Condition::unknown("partial-report"),
        Some(_) => Condition::good(),
    }
}

fn critical_warning(report: &Value) -> Option<u64> {
    report["nvme_smart_health_information_log"]["critical_warning"].as_u64()
}

fn warnings(status: u8, report: &Value) -> Condition {
    let sectors = report["ata_smart_attributes"]["table"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["id"].as_u64().is_some_and(|id| SECTORS.contains(&id)))
        .any(|row| row["raw"]["value"].as_u64().is_some_and(|count| count > 0));
    let media = report["nvme_smart_health_information_log"]["media_errors"]
        .as_u64()
        .is_some_and(|count| count > 0);
    watch(sectors || media, "bad-sectors")
        .or_worse(watch(status & PAST_THRESHOLD != 0, "past-threshold"))
}

fn wear(report: &Value) -> Option<u64> {
    [
        &report["nvme_smart_health_information_log"]["percentage_used"],
        &report["endurance_used"]["current_percent"],
        &report["scsi_percentage_used_endurance_indicator"],
    ]
    .iter()
    .find_map(|field| field.as_u64())
}
