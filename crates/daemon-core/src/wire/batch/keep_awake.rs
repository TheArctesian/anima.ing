//! The setting "Keep awake" of a device between a daemon and its hub (K8 Section 15).

use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};

/// The `keepAwake` member of the hub's `Accepted`: when the daemon is to keep its computer awake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeepAwakeMode {
    Never,
    /// Only while the computer has mains power; a computer with no battery always has it.
    OnMains,
    Always,
}

/// What the daemon does about the sleep of its computer now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeepAwakeState {
    /// The computer does not sleep when it is idle.
    Held,
    /// Linux: the system lets the daemon hold only its own idle sleep; a desktop session can still
    /// make the computer sleep.
    HeldIdle,
    /// The mode is `never`, or the hub has not told one yet.
    Off,
    /// The mode is `on_mains` and the computer runs on its battery.
    OnBattery,
    /// The mode is `on_mains` and the daemon cannot read where the power comes from.
    PowerUnknown,
    /// The system refused the hold, or its program is missing.
    Unavailable,
    /// The daemon cannot keep this kind of system awake.
    Unsupported,
}

/// The `keepAwake` member of a `Batch`. Its presence says that the daemon takes the setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchKeepAwake {
    pub state: KeepAwakeState,
}

/// A member that this program cannot read is `None`, so it never drops the rest of its body.
pub(in crate::wire) fn read_or_none<'de, D, T>(input: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let member = serde_json::Value::deserialize(input)?;
    Ok(serde_json::from_value(member).ok())
}
