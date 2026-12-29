use super::{Kind, Outcome, Reading, TestResult, arguments, assess, selftest};
use crate::condition::Health;
use serde_json::{Value, json};

fn read(status: u8, mut report: Value) -> Reading {
    report["smartctl"] = json!({"exit_status": status});
    let Outcome::Read(reading) = assess(false, status, report.to_string().as_bytes()) else {
        panic!("the drive answered");
    };
    reading
}

fn told(reading: &Reading) -> (Health, Option<&str>) {
    (
        reading.condition.health,
        reading.condition.reason.as_deref(),
    )
}

#[test]
fn a_healthy_sata_drive_reports_its_temperature_and_last_test() {
    let reading = read(
        0,
        json!({
            "smart_status": {"passed": true},
            "temperature": {"current": 38},
            "power_on_time": {"hours": 1000},
            "ata_smart_attributes": {"table": [{"id": 5, "raw": {"value": 0}}]},
            "ata_smart_self_test_log": {"standard": {"table": [
                {"type": {"value": 1}, "status": {"value": 0}, "lifetime_hours": 990},
                {"type": {"value": 2}, "status": {"value": 0x10}, "lifetime_hours": 10}
            ]}}
        }),
    );
    assert_eq!(told(&reading), (Health::Good, None));
    assert_eq!(reading.temperature, Some(38));
    let test = reading.last_test.expect("a test");
    assert_eq!(
        (test.kind, test.result, test.hours_ago),
        (Kind::Short, TestResult::Passed, Some(10))
    );
}

#[test]
fn a_healthy_nvme_drive_reports_its_wear() {
    let reading = read(
        0,
        json!({
            "smart_status": {"passed": true, "nvme": {"value": 0}},
            "nvme_smart_health_information_log": {"critical_warning": 0, "percentage_used": 4, "media_errors": 0},
            "nvme_self_test_log": {"table": [{"self_test_code": {"value": 2}, "self_test_result": {"value": 0}}]}
        }),
    );
    assert_eq!(told(&reading), (Health::Good, None));
    assert_eq!(reading.wear_percent, Some(4));
    assert_eq!(reading.last_test.expect("a test").kind, Kind::Long);
}

#[test]
fn a_drive_that_says_it_fails_is_to_be_replaced_whatever_else_it_says() {
    for (status, report) in [
        (8, json!({"smart_status": {"passed": false}})),
        (0x18 | 4, json!({"smart_status": {"passed": true}})),
        (
            8,
            json!({"smart_status": {"passed": false}, "nvme_smart_health_information_log": {"critical_warning": 4}}),
        ),
        (
            8,
            json!({"smart_status": {"passed": false}, "nvme_smart_health_information_log": {"critical_warning": 6}}),
        ),
    ] {
        assert_eq!(
            told(&read(status, report)),
            (Health::Replace, Some("smart-failed"))
        );
    }
}

#[test]
fn early_signs_are_watched_and_heat_alone_is_not_a_failure() {
    let passed = json!({"passed": true});
    for (status, report, reason) in [
        (
            8,
            json!({"smart_status": {"passed": false, "nvme": {"value": 2}}, "nvme_smart_health_information_log": {"critical_warning": 2}}),
            "too-hot",
        ),
        (
            0,
            json!({"smart_status": passed, "ata_smart_attributes": {"table": [{"id": 197, "raw": {"value": 8}}]}}),
            "bad-sectors",
        ),
        (
            0,
            json!({"smart_status": passed, "nvme_smart_health_information_log": {"critical_warning": 0, "media_errors": 1}}),
            "bad-sectors",
        ),
        (
            0,
            json!({"smart_status": passed, "endurance_used": {"current_percent": 95}}),
            "worn",
        ),
        (0x20, json!({"smart_status": passed}), "past-threshold"),
        (
            0x80,
            json!({"smart_status": passed, "ata_smart_self_test_log": {"standard": {"table": [
            {"type": {"value": 2}, "status": {"value": 0x70}}]}}}),
            "self-test-failed",
        ),
    ] {
        assert_eq!(told(&read(status, report)), (Health::Watch, Some(reason)));
    }
}

#[test]
fn a_drive_that_does_not_answer_in_full_is_unknown_and_never_good() {
    for (status, report, reason) in [
        (0, json!({}), "not-supported"),
        (
            4,
            json!({"smart_status": {"passed": true}}),
            "partial-report",
        ),
        (2, json!({"device": {"protocol": "ATA"}}), "not-supported"),
    ] {
        assert_eq!(told(&read(status, report)), (Health::Unknown, Some(reason)));
    }
    let mismatch = br#"{"smartctl":{"exit_status":0},"smart_status":{"passed":true}}"#;
    for (status, bytes) in [(64, mismatch.as_slice()), (127, b"".as_slice())] {
        let Outcome::Read(reading) = assess(false, status, bytes) else {
            panic!("the drive answered");
        };
        assert_eq!(told(&reading), (Health::Unknown, Some("unreadable")));
    }
    let Outcome::Read(adapter) = assess(true, 1, br#"{"smartctl":{"exit_status":1}}"#) else {
        panic!("the adapter answered");
    };
    assert_eq!(told(&adapter), (Health::Unknown, Some("usb-adapter")));
}

#[test]
fn old_error_log_entries_alone_do_not_worry_a_person() {
    assert_eq!(
        told(&read(0x40, json!({"smart_status": {"passed": true}}))),
        (Health::Good, None)
    );
}

#[test]
fn a_sleeping_drive_is_left_asleep() {
    assert_eq!(assess(false, 3, b"{}"), Outcome::Asleep);
}

fn ata_log(rows: &[(u64, u64)]) -> Value {
    let table: Vec<_> = rows
        .iter()
        .map(|(kind, status)| json!({"type": {"value": kind}, "status": {"value": status}}))
        .collect();
    json!({"smart_status": {"passed": true}, "ata_smart_self_test_log": {"standard": {"table": table}}})
}

#[test]
fn a_failed_test_counts_until_a_newer_long_test_passes() {
    let failed = 0x70;
    for (rows, health) in [
        ([(1, 0), (2, failed)], Health::Watch),
        ([(2, 0x10), (1, failed)], Health::Watch),
        ([(2, 0), (2, failed)], Health::Good),
        ([(0x82, 0), (1, failed)], Health::Good),
    ] {
        assert_eq!(told(&read(0, ata_log(&rows))).0, health, "{rows:?}");
    }
    let row = |code, result| json!({"self_test_code": {"value": code}, "self_test_result": {"value": result}});
    let nvme = json!({"smart_status": {"passed": true}, "nvme_self_test_log": {"table": [row(1, 0), row(2, 7)]}});
    assert_eq!(told(&read(0, nvme)).0, Health::Watch);
}

#[test]
fn the_exit_bit_for_a_failed_test_is_enough_without_the_log() {
    let reading = read(0x80, json!({"smart_status": {"passed": true}}));
    assert_eq!(told(&reading), (Health::Watch, Some("self-test-failed")));
}

#[test]
fn the_hour_of_an_ata_test_starts_again_after_sixteen_bits() {
    for (powered, logged, ago) in [
        (70_000, 4_454, Some(10)),
        (65_540, 65_530, Some(10)),
        (1_000, 990, Some(10)),
        (1_000, 2_000, None),
    ] {
        let mut report = ata_log(&[(1, 0)]);
        report["power_on_time"] = json!({"hours": powered});
        report["ata_smart_self_test_log"]["standard"]["table"][0]["lifetime_hours"] = json!(logged);
        assert_eq!(selftest::latest(&report).expect("a test").hours_ago, ago);
    }
}

#[test]
fn every_drive_that_can_sleep_is_asked_for_its_power_state_first() {
    let disk = |path: &str, tran: &str| {
        serde_json::from_value(json!({"path": path, "type": "disk", "tran": tran})).expect("a disk")
    };
    assert_eq!(
        arguments(&disk("/dev/sda", "sata")),
        [
            "--json",
            "--all",
            "--nocheck=standby,3",
            "--device=sat",
            "/dev/sda"
        ]
    );
    assert_eq!(
        arguments(&disk("/dev/sdb", "usb")),
        ["--json", "--all", "--nocheck=standby,3", "/dev/sdb"]
    );
}
