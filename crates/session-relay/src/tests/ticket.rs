//! The hash of a ticket's token (K4 Section 1, API-009) and its form on the control stream.

use crate::TicketHash;

/// 32 bytes of 7 in unpadded base64url.
const TOKEN: &str = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc";

#[test]
fn api_009_text_that_is_not_one_canonical_token_has_no_hash() {
    assert!(TicketHash::of(TOKEN).is_some());
    assert!(TicketHash::of(&TOKEN[..42]).is_none());
    assert!(TicketHash::of(&format!("{TOKEN}=")).is_none());
    assert!(TicketHash::of(&format!("+{}", &TOKEN[1..])).is_none());
    // The last character carries 2 unused bits; a spelling that sets them is refused.
    assert!(TicketHash::of(&format!("{}d", &TOKEN[..42])).is_none());
}

#[test]
fn k4_15_2_a_hash_comes_back_as_it_was_and_no_other_text_reads() {
    let hash = TicketHash::of(TOKEN).unwrap();
    let text = serde_json::to_string(&hash).unwrap();
    assert_ne!(text, format!("\"{TOKEN}\""));
    assert_eq!(serde_json::from_str::<TicketHash>(&text).unwrap(), hash);
    for other in ["\"\"", "\"AAAA\"", "7", "\"not base64\""] {
        assert!(
            serde_json::from_str::<TicketHash>(other).is_err(),
            "{other}"
        );
    }
    assert!(!format!("{hash:?}").contains(text.trim_matches('"')));
}
