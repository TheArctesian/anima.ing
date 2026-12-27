//! The key that the link of a client made for one direct session (K4 Section 15.1).

use std::{fmt, str::FromStr};

const KIND: &str = "nodekey:";
const DIGITS: usize = 64;

/// As the link writes it, `nodekey:` and 64 lower-case hex digits, so it is one word of a line of the link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerKey(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a viewer key is `nodekey:` and 64 lower-case hex digits")]
pub struct NoViewerKey;

impl FromStr for ViewerKey {
    type Err = NoViewerKey;

    fn from_str(text: &str) -> Result<Self, NoViewerKey> {
        let digits = text.strip_prefix(KIND).ok_or(NoViewerKey)?;
        let hex = |byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
        if digits.len() != DIGITS || !digits.bytes().all(hex) {
            return Err(NoViewerKey);
        }
        Ok(Self(text.to_owned()))
    }
}

impl fmt::Display for ViewerKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::ViewerKey;

    #[test]
    fn k4_15_1_only_a_key_of_the_link_reads() {
        let digits = "0123456789abcdef".repeat(4);
        let key = format!("nodekey:{digits}");
        assert_eq!(key.parse::<ViewerKey>().unwrap().to_string(), key);
        for wrong in [
            digits.clone(),
            format!("nodekey:{}", digits.to_uppercase()),
            format!("nodekey:{}", &digits[1..]),
            format!("nodekey:{digits}0"),
            format!("nodekey:{}\nx", &digits[2..]),
            String::new(),
        ] {
            assert!(wrong.parse::<ViewerKey>().is_err(), "{wrong}");
        }
    }
}
