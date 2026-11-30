//! `KStringHandler::obscure` of KDE Frameworks, which krfb uses for the passwords in `krfbrc`
//! (LVS-004). It maps each UTF-16 unit `c` above `0x21` to `0x1001F - c` and keeps each other
//! unit, so it is its own inverse.

use zeroize::Zeroizing;

/// The obscured form of `text`; applied to an obscured text, it gives the text back.
#[must_use]
pub fn obscure(text: &str) -> Zeroizing<String> {
    let units: Zeroizing<Vec<u16>> = Zeroizing::new(text.encode_utf16().map(flip).collect());
    Zeroizing::new(
        char::decode_utf16(units.iter().copied())
            .map(|unit| unit.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect(),
    )
}

const fn flip(unit: u16) -> u16 {
    if unit > 0x21 {
        // 0x1001F - c, kept to 16 bits as KDE keeps it.
        0x001F_u16.wrapping_sub(unit)
    } else {
        unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lvs_004_obscure_matches_kde_for_known_values() {
        // 0x1001F - 'a' (0x61) = 0xFFBE; 0x1001F - '2' (0x32) = 0xFFED; '!' (0x21) and ' ' stay.
        assert_eq!(*obscure("a"), "\u{FFBE}");
        assert_eq!(*obscure("2"), "\u{FFED}");
        assert_eq!(*obscure("A~"), "\u{FFDE}\u{FFA1}");
        assert_eq!(*obscure("! "), "! ");
        assert_eq!(*obscure(""), "");
    }

    #[test]
    fn lvs_004_obscure_is_its_own_inverse_for_each_printable_character() {
        let printable: String = (0x22_u8..=0x7E).map(char::from).collect();
        let once = obscure(&printable);
        assert!(once.chars().all(|c| ('\u{FFA1}'..='\u{FFFD}').contains(&c)));
        assert_eq!(*obscure(&once), printable);
    }
}
