//! The self-test log of a drive, newest test first.
use super::{Kind, SelfTest, TestResult};
use serde_json::Value;

/// Exit bit 7: the log holds a failed test that no newer full test has outdated.
const FAILED_TEST_LOGGED: u8 = 0b1000_0000;

pub fn latest(report: &Value) -> Option<SelfTest> {
    log(report).into_iter().next()
}

/// A failed test counts until a long test after it passes, as smartctl itself counts it.
pub fn failed(status: u8, report: &Value) -> bool {
    status & FAILED_TEST_LOGGED != 0
        || log(report)
            .iter()
            .take_while(|test| (test.kind, test.result) != (Kind::Long, TestResult::Passed))
            .any(|test| test.result == TestResult::Failed)
}

fn log(report: &Value) -> Vec<SelfTest> {
    let powered = report["power_on_time"]["hours"].as_u64();
    let rows = |table: &'_ Value| table.as_array().cloned().unwrap_or_default();
    let ata = rows(&report["ata_smart_self_test_log"]["standard"]["table"]);
    let nvme = rows(&report["nvme_self_test_log"]["table"]);
    ata.iter()
        .filter_map(|row| from_ata(row, powered))
        .chain(nvme.iter().filter_map(|row| from_nvme(row, powered)))
        .collect()
}

fn from_ata(row: &Value, powered: Option<u64>) -> Option<SelfTest> {
    Some(SelfTest {
        kind: kind(row["type"]["value"].as_u64()? & 0x7f),
        // The high four bits hold the outcome.
        result: match row["status"]["value"].as_u64()? >> 4 {
            0 => TestResult::Passed,
            3..=8 => TestResult::Failed,
            15 => TestResult::Running,
            _ => TestResult::Stopped,
        },
        hours_ago: powered
            .zip(row["lifetime_hours"].as_u64())
            .and_then(|(now, then)| ata_hours_since(now, then)),
    })
}

/// ATA logs the hour in 16 bits, so it starts again after 65,536 hours. The nearest hour in the
/// past that fits is taken.
fn ata_hours_since(now: u64, then: u64) -> Option<u64> {
    const TURN: u64 = 1 << 16;
    if now < TURN {
        now.checked_sub(then)
    } else {
        Some((now % TURN + TURN).checked_sub(then)? % TURN)
    }
}

fn from_nvme(row: &Value, powered: Option<u64>) -> Option<SelfTest> {
    Some(SelfTest {
        kind: kind(row["self_test_code"]["value"].as_u64()?),
        result: match row["self_test_result"]["value"].as_u64()? {
            0 => TestResult::Passed,
            5..=7 => TestResult::Failed,
            1..=4 | 8 | 9 => TestResult::Stopped,
            _ => return None,
        },
        hours_ago: powered
            .zip(row["power_on_hours"].as_u64())
            .and_then(|(now, then)| now.checked_sub(then)),
    })
}

fn kind(code: u64) -> Kind {
    match code {
        1 => Kind::Short,
        2 => Kind::Long,
        _ => Kind::Other,
    }
}
