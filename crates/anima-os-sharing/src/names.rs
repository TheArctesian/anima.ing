//! Names that people type, before they reach a file of Samba.
//!
//! Such a file has one option on each line and gives ASCII signs a meaning. So only the ASCII signs
//! that are listed here pass, and a letter of another script always passes.
#[cfg(test)]
mod tests;

/// Sections of the Samba configuration that are not shares, and shares with a meaning of their own.
const RESERVED: [&str; 7] = [
    "global", "globals", "homes", "printers", "netlogon", "sysvol", "ipc",
];

/// The names that a person cannot have: accounts of the server, and words of Samba.
const ACCOUNTS: [&str; 5] = ["root", "admin", "administrator", "guest", "nobody"];

/// Two names with one key are the same name for Samba, which compares capital letters.
pub fn key(name: &str) -> String {
    name.to_uppercase().to_lowercase()
}

pub fn is_for_a_person(name: &str) -> bool {
    let first = name.chars().next();
    let key = key(name);
    plain(name, 32, "-_.'")
        && first.is_some_and(|first| !first.is_ascii() || first.is_ascii_alphanumeric())
        && !ACCOUNTS.contains(&key.as_str())
        && !key.starts_with("anima-")
}

/// Whether a folder can have its own name on the network.
pub fn is_for_a_share(name: &str) -> bool {
    plain(name, 64, "-_.'()&!@~") && !RESERVED.contains(&key(name).as_str())
}

fn plain(name: &str, longest: usize, signs: &str) -> bool {
    let allowed = |letter: char| {
        if letter.is_ascii() {
            letter.is_ascii_alphanumeric() || letter == ' ' || signs.contains(letter)
        } else {
            !letter.is_control()
                && !letter.is_whitespace()
                && !is_invisible(letter)
                && !UNSURE.contains(&letter)
        }
    };
    (1..=longest).contains(&name.chars().count())
        && name.chars().all(allowed)
        && name.trim() == name
        && !name.starts_with('.')
        && !name.ends_with('.')
        // Samba reads two spaces as one.
        && !name.contains("  ")
}

/// The two letters whose small letter is one that Samba takes for another name than `key` does. Each
/// other pair of letters that Samba takes for the same has one key, as a test shows for all letters.
const UNSURE: [char; 2] = ['\u{130}', '\u{1e9e}'];

/// Letters that make two names look the same, or that turn the direction of the text.
fn is_invisible(letter: char) -> bool {
    matches!(letter,
        '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff0}'..='\u{ffff}' | '\u{e0000}'..='\u{e0fff}')
}
