//! Passwords that a stranger tries first. Samba has no limit on the tries.
use std::collections::HashSet;

/// Words of the most used passwords, longer ones first. A password needs more than these, the name
/// of its person, digits and signs.
const WORDS: [&str; 38] = [
    "qwertyuiop",
    "qwertzuiop",
    "asdfghjkl",
    "password",
    "passwort",
    "iloveyou",
    "sunshine",
    "princess",
    "football",
    "baseball",
    "superman",
    "starwars",
    "whatever",
    "computer",
    "internet",
    "changeme",
    "zxcvbnm",
    "yxcvbnm",
    "letmein",
    "welcome",
    "trustno",
    "default",
    "qwerty",
    "qwertz",
    "azerty",
    "batman",
    "monkey",
    "dragon",
    "master",
    "shadow",
    "secret",
    "server",
    "family",
    "admin",
    "login",
    "guest",
    "hello",
    "anima",
];
/// Letters beside those words.
const OWN_LETTERS: usize = 4;
const DIFFERENT: usize = 5;

pub fn is_weak(password: &str, name: &str) -> bool {
    let password = password.to_lowercase();
    let signs: Vec<char> = password.chars().collect();
    let different: HashSet<_> = signs.iter().collect();
    different.len() < DIFFERENT
        || repeats(&signs)
        || is_a_row(&signs)
        || is_only_known(&password, name)
}

/// One part again and again, such as `anna7anna7anna7`.
fn repeats(signs: &[char]) -> bool {
    (1..=signs.len() / 2).any(|part| signs.iter().zip(&signs[part..]).all(|(a, b)| a == b))
}

/// Neighbours, such as `123456789012` or `abcdefghijkl`, with few breaks.
fn is_a_row(signs: &[char]) -> bool {
    let is_break = |pair: &&[char]| {
        let (a, b) = (pair[0], pair[1]);
        u32::from(a).abs_diff(u32::from(b)) > 1 && ![('9', '0'), ('0', '9')].contains(&(a, b))
    };
    signs.windows(2).filter(is_break).count() * 4 < signs.len()
}

fn is_only_known(password: &str, name: &str) -> bool {
    let whole = letters_and_digits(password);
    let name = name.to_lowercase();
    let mut rest = whole.clone();
    let parts = name.split(' ').map(letters_and_digits);
    for part in parts.filter(|part| part.chars().count() > 1) {
        rest = rest.replace(&part, " ");
    }
    for word in WORDS {
        rest = rest.replace(word, " ");
    }
    let own = rest.chars().filter(|sign| sign.is_alphabetic()).count();
    rest != whole && own < OWN_LETTERS
}

fn letters_and_digits(text: &str) -> String {
    text.chars().filter(|sign| sign.is_alphanumeric()).collect()
}
