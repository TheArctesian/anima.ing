//! What the page may ask about the drives of the system.
use crate::linux::owner::{Agreed, checked, typed};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};

/// How many characters of the serial number the owner types.
const TYPED: usize = 4;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Protect,
    Replace,
}

impl Kind {
    pub const fn word(self) -> &'static str {
        match self {
            Self::Protect => "protect",
            Self::Replace => "replace",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub kind: Kind,
    /// The name of the drive in the reading, which is an argument of the program.
    #[serde(deserialize_with = "drive_id")]
    pub drive: String,
}

/// The drive as the plan showed it.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Shown {
    model: Option<String>,
    serial: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Erase {
    pub kind: Kind,
    #[serde(deserialize_with = "token")]
    plan: String,
    drive: Shown,
    #[serde(deserialize_with = "typed")]
    last_four: String,
    #[serde(rename = "confirmed")]
    _agreed: Agreed,
}

impl Erase {
    /// The end of the serial number, in small or capital letters. A shorter number is typed whole.
    pub fn typed_right(&self) -> bool {
        let serial: Vec<char> = self.drive.serial.trim().chars().collect();
        let end: String = serial[serial.len().saturating_sub(TYPED)..]
            .iter()
            .collect();
        !end.is_empty() && self.last_four.trim().eq_ignore_ascii_case(&end)
    }

    pub fn confirmed(&self) -> Value {
        json!({"plan":self.plan,"confirmed":[self.drive]})
    }
}

fn is_hex(text: &str) -> bool {
    text.bytes()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn drive_id<'de, D: Deserializer<'de>>(from: D) -> Result<String, D::Error> {
    checked(from, |text| text.len() == 16 && is_hex(text))
}

fn token<'de, D: Deserializer<'de>>(from: D) -> Result<String, D::Error> {
    checked(from, |text| text.len() == 64 && is_hex(text))
}
