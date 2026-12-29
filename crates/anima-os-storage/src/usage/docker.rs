//! The sizes that Docker reports for applications and for their data.
use std::time::Duration;

use anima_os_disks::command;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Docker {
    pub apps: u64,
    pub data: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Row {
    r#type: String,
    size: String,
}

pub fn read() -> Option<Docker> {
    let (status, bytes) = command::observe(
        "docker",
        &["system", "df", "--format", "{{json .}}"],
        Duration::from_secs(60),
    )
    .ok()?;
    (status == 0).then(|| parse(&bytes)).flatten()
}

fn parse(bytes: &[u8]) -> Option<Docker> {
    let mut sizes = Docker::default();
    let mut rows = 0;
    for line in std::str::from_utf8(bytes).ok()?.lines() {
        let row: Row = serde_json::from_str(line).ok()?;
        let size = human(&row.size)?;
        rows += 1;
        if row.r#type == "Local Volumes" {
            sizes.data += size;
        } else {
            sizes.apps += size;
        }
    }
    (rows > 0).then_some(sizes)
}

/// Docker writes `1.23GB`, with decimal units.
fn human(text: &str) -> Option<u64> {
    let split = text.find(|c: char| c.is_ascii_alphabetic())?;
    let (number, unit) = text.split_at(split);
    let scale: u64 = match unit {
        "B" => 1,
        "kB" => 1_000,
        "MB" => 1_000_000,
        "GB" => 1_000_000_000,
        "TB" => 1_000_000_000_000,
        _ => return None,
    };
    let (whole, part) = number.split_once('.').unwrap_or((number, ""));
    let digits = u32::try_from(part.len()).ok()?;
    let part = if part.is_empty() {
        0
    } else {
        part.parse::<u64>().ok()?.checked_mul(scale)? / 10_u64.checked_pow(digits)?
    };
    whole
        .parse::<u64>()
        .ok()?
        .checked_mul(scale)?
        .checked_add(part)
}

#[cfg(test)]
mod tests {
    use super::{Docker, human, parse};

    #[test]
    fn volumes_are_data_and_the_rest_belongs_to_the_applications() {
        let rows = br#"{"Type":"Images","Size":"1.5GB"}
{"Type":"Containers","Size":"0B"}
{"Type":"Local Volumes","Size":"20.25MB"}
{"Type":"Build Cache","Size":"3kB"}"#;
        assert_eq!(
            parse(rows),
            Some(Docker {
                apps: 1_500_003_000,
                data: 20_250_000
            })
        );
        assert_eq!(parse(b""), None);
        assert_eq!(parse(br#"{"Type":"Images","Size":"N/A"}"#), None);
        assert_eq!(human("7.125XB"), None);
    }
}
