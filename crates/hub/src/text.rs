//! Plain text has no control character and nothing that hides, reorders or breaks text when it
//! is shown (Q2-11). Each domain decides what to do with a bad character.

/// Format characters (Unicode Cf) and the line and paragraph separators (Zl, Zp).
#[must_use]
pub fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{600}'..='\u{605}' | '\u{61c}' | '\u{6dd}' | '\u{70f}'
        | '\u{890}'..='\u{891}' | '\u{8e2}' | '\u{180e}'
        | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
        | '\u{feff}' | '\u{fff9}'..='\u{fffb}'
        | '\u{110bd}' | '\u{110cd}' | '\u{13430}'..='\u{1343f}' | '\u{1bca0}'..='\u{1bca3}'
        | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e007f}')
}

#[must_use]
pub fn is_plain(s: &str) -> bool {
    !s.chars().any(|c| c.is_control() || is_invisible(c))
}

/// Whether each invisible character of `s` is a joiner that shapes what a person sees: U+200C or
/// U+200D directly between two characters that show, of which one or both are not ASCII. So an
/// emoji of many parts and a word in Persian or Hindi pass, and `pass\u{200d}word` does not.
#[must_use]
pub fn hides_nothing(s: &str) -> bool {
    let shows = |c: &char| !c.is_whitespace() && !c.is_control() && !is_invisible(*c);
    let mut before = None;
    let mut rest = s.chars().peekable();
    while let Some(c) = rest.next() {
        if is_invisible(c) {
            let around = before.filter(shows).zip(rest.peek().copied().filter(shows));
            let shapes = around.is_some_and(|(left, right)| !left.is_ascii() || !right.is_ascii());
            if !matches!(c, '\u{200c}' | '\u{200d}') || !shapes {
                return false;
            }
        }
        before = Some(c);
    }
    true
}

/// The text without control or invisible characters, at most `max_chars` characters.
#[must_use]
pub fn clean(s: &str, max_chars: usize) -> String {
    s.chars()
        .filter(|c| !c.is_control() && !is_invisible(*c))
        .take(max_chars)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{clean, hides_nothing, is_invisible, is_plain};

    fn all_invisible(chars: impl IntoIterator<Item = char>) -> bool {
        chars.into_iter().all(is_invisible)
    }

    #[test]
    fn q2_11_format_characters_and_separators_are_invisible() {
        let bidi_controls = [
            '\u{61c}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202e}', '\u{2066}', '\u{2069}',
        ];
        let zero_width = [
            '\u{200b}', '\u{200c}', '\u{200d}', '\u{2060}', '\u{feff}', '\u{ad}',
        ];
        let separators = ['\u{2028}', '\u{2029}'];
        let tags = ['\u{e0001}', '\u{e0020}', '\u{e007f}'];
        let less_common = ['\u{890}', '\u{8e2}', '\u{110bd}', '\u{1d173}'];
        for c in bidi_controls
            .into_iter()
            .chain(zero_width)
            .chain(separators)
            .chain(tags)
            .chain(less_common)
        {
            assert!(is_invisible(c), "{}", c.escape_unicode());
        }
    }

    #[test]
    fn q2_11_line_and_paragraph_separators_are_invisible() {
        assert!(all_invisible(['\u{2028}', '\u{2029}']));
    }

    #[test]
    fn q2_11_tag_characters_are_invisible() {
        assert!(all_invisible(['\u{e0001}', '\u{e0020}', '\u{e007f}']));
    }

    #[test]
    fn q2_11_plain_text_passes_and_bad_characters_do_not() {
        assert!(is_plain("Küche \u{4e2d} 12:30, a-b_c"));
        assert!(!is_plain("a\nb"));
        assert!(!is_plain("a\u{2028}b"));
        assert!(!is_plain("a\u{202e}b"));
    }

    #[test]
    fn q2_11_a_joiner_that_shapes_text_hides_nothing_and_each_other_mark_does() {
        for shown in [
            "Küche 漢 🙂 ❤\u{fe0f} 👍🏽 🇫🇮",
            "👩\u{200d}💻 👨\u{200d}👩\u{200d}👧 ❤\u{fe0f}\u{200d}🔥",
            "می\u{200c}خواهم PDF\u{200c}ها",
            "क्\u{200d}ष",
        ] {
            assert!(hides_nothing(shown), "{shown}");
        }
        for hidden in [
            "pass\u{200d}word",
            "a\u{200c} é",
            "\u{200d}é",
            "é\u{200d}",
            "é\u{200d}\u{200d}é",
            "a\u{200b}b",
            "a\u{202e}b",
            "é\u{200f}é",
            "é\u{2066}é",
            "a\u{2028}b",
            "a\u{ad}b",
            "a\u{feff}b",
            "🏴\u{e0067}\u{e007f}",
        ] {
            assert!(!hides_nothing(hidden), "{hidden:?}");
        }
    }

    #[test]
    fn q2_11_clean_strips_then_truncates_by_characters_not_bytes() {
        assert_eq!(clean("a\r\nb\u{200b}c\u{1b}d", 10), "abcd");
        assert_eq!(
            clean("\u{e4}\u{4e2d}\u{e4}\u{4e2d}", 3),
            "\u{e4}\u{4e2d}\u{e4}"
        );
    }
}
