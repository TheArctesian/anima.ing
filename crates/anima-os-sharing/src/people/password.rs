//! A password, and the only form of it that is stored.
//!
//! SMB proves a password with its NT key, the MD4 sum of its UTF-16 text (MS-NLMP 3.3.1), so the
//! server must keep that key. It opens the shares like the password itself: it stays in files
//! that only root can read, and `Debug` hides it.
mod md4;

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use zeroize::Zeroizing;

use crate::{Error, Result};

const LENGTH: std::ops::RangeInclusive<usize> = 12..=128;

/// It has no `Serialize`, and it leaves the memory at the end.
pub struct Password(Zeroizing<String>);

#[derive(Clone, PartialEq, Eq)]
pub struct Key(Zeroizing<[u8; 16]>);

impl Password {
    pub fn key(&self) -> Result<Key> {
        if !LENGTH.contains(&self.0.chars().count()) || self.0.chars().any(char::is_control) {
            return Err(Error::BadPassword);
        }
        Ok(Key::of(&self.0))
    }
}

impl Key {
    fn of(password: &str) -> Self {
        let text: Vec<u8> = password.encode_utf16().flat_map(u16::to_le_bytes).collect();
        Self(Zeroizing::new(md4::sum(&Zeroizing::new(text))))
    }

    /// 32 capital hexadecimal digits, as Samba reads it.
    pub fn text(&self) -> Zeroizing<String> {
        use fmt::Write as _;
        let mut text = Zeroizing::new(String::with_capacity(32));
        for byte in self.0.iter() {
            // Writing to a text cannot fail.
            let _ = write!(text, "{byte:02X}");
        }
        text
    }

    fn parse(text: &str) -> Option<Self> {
        if text.len() != 32 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let mut key = Zeroizing::new([0; 16]);
        for (at, byte) in key.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&text[2 * at..2 * at + 2], 16).ok()?;
        }
        Some(Self(key))
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(hidden)")
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Key(hidden)")
    }
}

impl<'de> Deserialize<'de> for Password {
    fn deserialize<D: Deserializer<'de>>(input: D) -> std::result::Result<Self, D::Error> {
        String::deserialize(input).map(|text| Self(Zeroizing::new(text)))
    }
}

impl Serialize for Key {
    fn serialize<S: Serializer>(&self, output: S) -> std::result::Result<S::Ok, S::Error> {
        output.serialize_str(&self.text())
    }
}

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(input: D) -> std::result::Result<Self, D::Error> {
        let text = Zeroizing::new(String::deserialize(input)?);
        // The text must not be in the error.
        Self::parse(&text).ok_or_else(|| D::Error::custom("a key is damaged"))
    }
}

#[cfg(test)]
mod tests {
    use super::Key;

    #[test]
    fn the_key_is_the_one_that_windows_makes() {
        let known = "8846F7EAEE8FB117AD06BDD830B7586C";
        assert_eq!(Key::of("password").text().as_str(), known);
        assert_eq!(Key::parse(known).unwrap(), Key::of("password"));
        assert!(Key::parse(&known[1..]).is_none() && Key::parse(&"é".repeat(16)).is_none());
    }
}
