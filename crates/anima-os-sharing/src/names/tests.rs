use super::{is_for_a_person, is_for_a_share, key};

#[test]
fn names_of_people_and_folders_pass() {
    for name in [
        "Anna",
        "Zoë",
        "Anna Maria",
        "O'Brien",
        "小明",
        "a.b-c_d",
        "7",
    ] {
        assert!(is_for_a_person(name), "{name}");
    }
    for name in ["Films", "Fotos & Videos", "Été 2026", "写真", "Work (old)"] {
        assert!(is_for_a_share(name), "{name}");
    }
}

#[test]
fn a_name_never_has_a_sign_with_a_meaning() {
    let signs = "\n\r\t\0\"\\/[]=;#%*?<>|:,+`^";
    for sign in signs.chars() {
        for name in [format!("a{sign}b"), format!("{sign}a"), format!("a{sign}")] {
            assert!(!is_for_a_person(&name), "{name:?}");
            assert!(!is_for_a_share(&name), "{name:?}");
        }
    }
    for name in [
        "",
        " a",
        "a ",
        "a  b",
        ".a",
        "a.",
        "a\u{a0}b",
        "a\u{2028}b",
        "a\u{202e}b",
        "a\u{85}b",
    ] {
        assert!(!is_for_a_person(name) && !is_for_a_share(name), "{name:?}");
    }
    // Samba reads these at the start as a group.
    for name in ["@wheel", "&staff", "-x", "!a"] {
        assert!(!is_for_a_person(name), "{name}");
    }
    assert!(!is_for_a_person(&"a".repeat(33)) && !is_for_a_share(&"a".repeat(65)));
}

#[test]
fn a_section_of_samba_is_not_a_share() {
    for name in [
        "global",
        "Globals",
        "HOMES",
        "homeſ",
        "prınters",
        "printers",
        "IPC",
    ] {
        assert!(!is_for_a_share(name), "{name}");
    }
}

#[test]
fn an_account_of_the_server_is_not_a_person() {
    for name in ["root", "Admin", "gueſt", "anima-person-02", "Anima-files"] {
        assert!(!is_for_a_person(name), "{name}");
    }
}

#[test]
fn capital_letters_make_no_other_name() {
    assert_eq!(key("Zoë"), key("ZOË"));
    assert_eq!(key("filmſ"), key("Films"));
}

/// Samba compares letter by letter, by the simple capital and small letter of each. Two names that
/// are one for Samba must have one key, or one of them must be refused.
#[test]
fn no_letter_is_the_same_for_samba_and_another_one_here() {
    let one = |mut letters: std::vec::IntoIter<char>| {
        let letter = letters.next()?;
        letters.next().is_none().then_some(letter)
    };
    let mut refused = Vec::new();
    for letter in '\u{80}'..=char::MAX {
        let small = one(letter.to_lowercase().collect::<Vec<_>>().into_iter());
        let capital = one(letter.to_uppercase().collect::<Vec<_>>().into_iter());
        let own = key(&letter.to_string());
        // A letter with no single small one has a simple one all the same: the first of its text.
        let small = small.or(letter.to_lowercase().next());
        let mut pairs = small.into_iter().chain(capital);
        if pairs.any(|other| key(&other.to_string()) != own) {
            let name = format!("a{letter}b");
            assert!(
                !is_for_a_share(&name) && !is_for_a_person(&name),
                "{letter:?}"
            );
            refused.push(letter);
        }
    }
    assert_eq!(refused, ['İ', 'ẞ']);
    assert!(is_for_a_share("Straße") && is_for_a_person("Çağla Işık"));
}
