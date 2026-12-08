//! The VNC password that the daemon makes (LVS-003): [`VNC_PASSWORD_CHARS`] characters from a
//! set with no characters that look the same (`0 O o 1 l I`).

use daemon_core::wire::{VNC_PASSWORD_CHARS, VncPassword};
use zeroize::Zeroizing;

/// The characters of a password: digits 2 to 9 and the letters without `I`, `O`, `l` and `o`.
pub const ALPHABET: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz";

/// The largest multiple of the alphabet's length that a byte can hold; a byte at or above it is
/// skipped, so each character is equally likely.
const FAIR: u8 = 224;

/// A new password from the random bytes that `fill` writes; `None` when `fill` fails.
pub fn make<E>(mut fill: impl FnMut(&mut [u8]) -> Result<(), E>) -> Option<VncPassword> {
    debug_assert_eq!(usize::from(FAIR) % ALPHABET.len(), 0);
    let mut text = Zeroizing::new(String::with_capacity(VNC_PASSWORD_CHARS));
    let mut bytes = Zeroizing::new([0_u8; 32]);
    while text.len() < VNC_PASSWORD_CHARS {
        fill(&mut bytes[..]).ok()?;
        for byte in bytes.iter().copied().filter(|byte| *byte < FAIR) {
            if text.len() == VNC_PASSWORD_CHARS {
                break;
            }
            text.push(char::from(ALPHABET[usize::from(byte) % ALPHABET.len()]));
        }
    }
    VncPassword::new(text)
}

/// A new password from the operating system's random source (a CSPRNG).
#[must_use]
pub fn from_os() -> Option<VncPassword> {
    make(getrandom::fill)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lvs_003_the_alphabet_has_no_look_alike_character() {
        assert_eq!(ALPHABET.len(), 56);
        for look_alike in b"0Oo1lI" {
            assert!(
                !ALPHABET.contains(look_alike),
                "{}",
                char::from(*look_alike)
            );
        }
        let mut sorted = ALPHABET.to_vec();
        sorted.dedup();
        assert_eq!(sorted.len(), ALPHABET.len(), "no character twice");
    }

    #[test]
    fn lvs_003_a_password_is_eight_characters_of_the_alphabet() {
        for _ in 0..200 {
            let password = from_os().unwrap();
            assert_eq!(password.expose().len(), 8);
            assert!(
                password
                    .expose()
                    .bytes()
                    .all(|byte| ALPHABET.contains(&byte))
            );
        }
    }

    #[test]
    fn lvs_003_bytes_above_the_fair_range_are_skipped() {
        let mut rounds = 0;
        let password = make(|bytes: &mut [u8]| {
            rounds += 1;
            let value = if rounds == 1 { 255 } else { 57 };
            bytes.fill(value);
            Ok::<(), ()>(())
        })
        .unwrap();
        assert_eq!(rounds, 2);
        assert_eq!(
            password.expose(),
            "33333333",
            "57 % 56 = 1, the second character"
        );
    }

    #[test]
    fn lvs_003_a_failed_random_source_makes_no_password() {
        assert!(make(|_: &mut [u8]| Err(())).is_none());
    }
}
