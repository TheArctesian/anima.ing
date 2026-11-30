//! The text of a model key: `anima-mk-` and 32 random bytes as base64url with no padding.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

use crate::fleet::credentials::Secret;

const PREFIX: &str = "anima-mk-";

/// Random bytes in one value.
pub const BYTES: usize = 32;

/// The value that `bytes` make: 9 characters of prefix and 43 of base64url.
#[must_use]
pub fn format(bytes: &[u8; BYTES]) -> String {
    let mut text = String::from(PREFIX);
    URL_SAFE_NO_PAD.encode_string(bytes, &mut text);
    text
}

/// A new value from the random source of the system.
///
/// # Errors
/// [`getrandom::Error`] when the system gives no random bytes.
pub fn fresh() -> Result<Secret, getrandom::Error> {
    let mut bytes = zeroize::Zeroizing::new([0_u8; BYTES]);
    getrandom::fill(bytes.as_mut())?;
    Ok(Secret::from(format(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l1_9_a_value_is_the_prefix_and_43_url_safe_characters() {
        let text = format(&[0xfb; BYTES]);
        assert_eq!(text.len(), 52);
        assert!(text.starts_with("anima-mk-"));
        assert_eq!(&text[9..], "-_v7-_v7-_v7-_v7-_v7-_v7-_v7-_v7-_v7-_v7-_s");
        assert!(!text.contains(['=', '+', '/']));
    }

    #[test]
    fn l1_9_the_same_bytes_give_the_same_value_and_others_differ() {
        assert_eq!(format(&[7; BYTES]), format(&[7; BYTES]));
        assert_ne!(format(&[7; BYTES]), format(&[8; BYTES]));
    }

    #[test]
    fn l1_9_two_fresh_values_differ() {
        let (one, two) = (fresh().unwrap(), fresh().unwrap());
        assert_eq!(one.expose().len(), 52);
        assert_ne!(one.expose(), two.expose());
    }
}
