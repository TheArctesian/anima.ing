//! The file names that Windows changes or refuses (TRL-028). Pure.
//!
//! Windows cuts the dots and spaces at the end of a name, so the file gets a different name
//! than the operator gave. It refuses some characters, and it opens a device in place of a file
//! for the names of devices, also with an extension.

/// The characters that Windows refuses in a name, apart from U+0000 to U+001F.
const REFUSED: [char; 7] = [':', '<', '>', '"', '|', '?', '*'];

/// The names of devices that take no digit.
const DEVICES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

/// The names of devices that take one digit, 1 to 9, or the superscripts 1, 2 and 3.
const PORTS: [&str; 2] = ["COM", "LPT"];

/// Whether Windows changes or refuses the name of `path`, that is the part after the last `/`
/// or `\`. The other parts are folders that the device already has.
pub(super) fn refuses(path: &str) -> bool {
    let name = path.rsplit_once(['/', '\\']).map_or(path, |(_, name)| name);
    name.ends_with(['.', ' '])
        || name.chars().any(|c| c <= '\u{1f}' || REFUSED.contains(&c))
        || is_device(name)
}

/// The check uses the part before the first dot, after the dots and spaces at the end are cut;
/// Windows also cuts the spaces at the end of that part. Letters can be of either case.
fn is_device(name: &str) -> bool {
    let whole = name.trim_end_matches(['.', ' ']);
    let base = whole
        .split_once('.')
        .map_or(whole, |(base, _)| base)
        .trim_end_matches(' ');
    DEVICES
        .iter()
        .any(|device| base.eq_ignore_ascii_case(device))
        || is_port(base)
}

fn is_port(base: &str) -> bool {
    let Some((at, _)) = base.char_indices().nth(3) else {
        return false;
    };
    let (prefix, digit) = base.split_at(at);
    let mut digit = digit.chars();
    PORTS.iter().any(|port| prefix.eq_ignore_ascii_case(port))
        && matches!(
            (digit.next(), digit.next()),
            (Some('1'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}'), None)
        )
}

#[cfg(test)]
mod tests {
    use super::refuses;

    #[test]
    fn trl_028_the_names_of_devices_are_refused_in_each_case_and_with_an_extension() {
        for name in [
            "CON",
            "con",
            "Prn",
            "aux",
            "NUL",
            "nul.txt",
            "NUL.tar.gz",
            "COM1",
            "com9",
            "LPT1",
            "lpt9.log",
            "COM\u{b9}",
            "lpt\u{b2}",
            "COM\u{b3}.txt",
            "nul .txt",
        ] {
            assert!(refuses(&format!("C:/Users/op/{name}")), "{name}");
        }
    }

    #[test]
    fn trl_028_a_name_that_only_starts_or_ends_like_a_device_is_allowed() {
        for name in [
            "CONSOLE",
            "connect.txt",
            "NULL",
            "aux_1",
            "COM0",
            "COM10",
            "LPT",
            "LPT\u{b4}",
            "COM1a",
            "my.nul",
            "lpt9x.log",
        ] {
            assert!(!refuses(&format!("/home/op/{name}")), "{name}");
        }
    }

    #[test]
    fn trl_028_a_name_that_ends_in_a_dot_or_a_space_is_refused() {
        for name in ["notes.", "notes ", "nul.", "con . ", ".", ".."] {
            assert!(refuses(&format!("/d/{name}")), "{name:?}");
        }
        assert!(!refuses("/d/.profile"), "a dot at the start is kept");
    }

    #[test]
    fn trl_028_a_name_with_a_refused_character_is_refused() {
        for name in [
            "a:b", "a<b", "a>b", "a\"b", "a|b", "a?b", "a*b", "a\u{0}b", "a\u{1f}b", "a\tb",
        ] {
            assert!(refuses(&format!("/d/{name}")), "{name:?}");
        }
        for name in ["a\u{7f}b", "a b", "été.txt", "a#b", "a%b"] {
            assert!(!refuses(&format!("/d/{name}")), "{name:?}");
        }
    }

    #[test]
    fn trl_028_only_the_part_after_the_last_separator_is_the_name() {
        assert!(
            !refuses("/C:/Users/op/notes.txt"),
            "a drive is a folder part"
        );
        assert!(!refuses("C:\\Users\\op\\notes.txt"));
        assert!(!refuses("/con/notes.txt"), "a folder is the device's own");
        assert!(refuses("C:\\Users\\op\\CON.txt"));
        assert!(refuses("/Users/op\\nul"), "either separator");
        assert!(refuses("aux"), "a path with no separator is a name");
        assert!(!refuses("/d/"), "no name: the device answers");
    }
}
