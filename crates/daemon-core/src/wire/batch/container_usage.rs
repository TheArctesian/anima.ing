//! The optional latest container sample in a device push (K8 Section 4, HOST-018).

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};
use serde_json::value::RawValue;

use crate::points::is_window_end;

const MAX_BYTES: usize = 64 * 1024;
pub const MAX_CONTAINER_USAGE: usize = 256;
pub const MAX_CONTAINER_MEMORY: u64 = (1 << 53) - 1;

/// One observation on the pushing device. An empty list is a complete observation with no readings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContainerUsageBatch {
    #[serde(with = "crate::wire::times")]
    pub at: DateTime<Utc>,
    pub items: Vec<ContainerUsage>,
}

/// CPU percent and memory of the exact full Docker container ID.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContainerUsage {
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub cpu_percent: Option<ContainerCpu>,
    pub memory_bytes: u64,
    #[serde(deserialize_with = "nullable")]
    pub memory_limit_bytes: Option<u64>,
}

/// Hundredths of a percent. The wire uses a JSON number between 0 and 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(into = "f64")]
pub struct ContainerCpu(u16);

impl ContainerCpu {
    #[must_use]
    pub const fn from_hundredths(value: u16) -> Option<Self> {
        if value <= 10_000 {
            Some(Self(value))
        } else {
            None
        }
    }
}

impl From<ContainerCpu> for f64 {
    fn from(value: ContainerCpu) -> Self {
        f64::from(value.0) / 100.0
    }
}

impl<'de> Deserialize<'de> for ContainerCpu {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let raw = Box::<RawValue>::deserialize(input)?;
        let text = raw.get();
        let value = text.parse::<f64>().map_err(D::Error::custom)?;
        if !hundredths_fit(text) {
            return Err(D::Error::custom(
                "container CPU has more than two decimal places",
            ));
        }
        ContainerCpu::try_from(value).map_err(D::Error::custom)
    }
}

/// Check scale before converting to a float, so rounding cannot hide extra precision.
fn hundredths_fit(text: &str) -> bool {
    let (digits, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    if digits.trim_matches(['0', '.']).is_empty() {
        return true;
    }
    let Ok(exponent) = exponent.parse::<i64>() else {
        return false;
    };
    let fractional = digits
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let trailing_zeros = digits
        .bytes()
        .rev()
        .filter(|digit| *digit != b'.')
        .take_while(|digit| *digit == b'0')
        .count();
    let scale = i64::try_from(fractional)
        .unwrap_or(i64::MAX)
        .saturating_sub(i64::try_from(trailing_zeros).unwrap_or(i64::MAX))
        .saturating_sub(exponent);
    scale <= 2
}

impl TryFrom<f64> for ContainerCpu {
    type Error = &'static str;

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the range check and rounding bound the hundredths to 0..=10000"
    )]
    fn try_from(value: f64) -> Result<Self, Self::Error> {
        let scaled = (value * 100.0).round();
        if (0.0..=100.0).contains(&value)
            && !value.is_sign_negative()
            && value.to_bits() == (scaled / 100.0).to_bits()
        {
            Ok(Self(scaled as u16))
        } else {
            Err("container CPU must be a percent with at most two decimal places")
        }
    }
}

impl ContainerUsageBatch {
    pub(in crate::wire) fn fits(&self) -> bool {
        let mut distinct = BTreeSet::new();
        is_window_end(self.at)
            && self.items.len() <= MAX_CONTAINER_USAGE
            && self.items.iter().all(|one| {
                full_id(&one.id)
                    && distinct.insert(&one.id)
                    && one.memory_bytes <= MAX_CONTAINER_MEMORY
                    && one
                        .memory_limit_bytes
                        .is_none_or(|limit| limit <= MAX_CONTAINER_MEMORY)
            })
    }
}

fn full_id(id: &str) -> bool {
    id.len() == 64
        && id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    input: D,
) -> Result<Option<T>, D::Error> {
    Option::deserialize(input)
}

/// Read the size of the actual wire member, including whitespace. The outer body has its own limit.
pub(super) fn deserialize<'de, D: Deserializer<'de>>(
    input: D,
) -> Result<Option<ContainerUsageBatch>, D::Error> {
    let raw = Box::<RawValue>::deserialize(input)?;
    if raw.get().len() > MAX_BYTES {
        return Err(D::Error::custom("container usage sample is too large"));
    }
    serde_json::from_str(raw.get())
        .map(Some)
        .map_err(|_| D::Error::custom("invalid container usage sample"))
}
