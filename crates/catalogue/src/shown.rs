//! The generated variables that a person types (OD-HOST-127, task H288): each one is generated,
//! and its label is a short plain text that Hosting shows beside its value.

use std::collections::BTreeMap;

use crate::Code;

/// The most characters of a label.
const LONGEST: usize = 60;
/// The characters of a label beside letters, digits and spaces. None of them is markup.
const PUNCTUATION: [char; 10] = ['.', ',', ':', ';', '\'', '(', ')', '/', '-', '@'];

/// One line of 1 to 60 characters: letters, digits, single spaces and plain punctuation.
fn plain(label: &str) -> bool {
    (1..=LONGEST).contains(&label.chars().count())
        && label.trim() == label
        && !label.contains("  ")
        && label
            .chars()
            .all(|found| found.is_alphanumeric() || found == ' ' || PUNCTUATION.contains(&found))
}

/// Each variable of `shown` is generated, with a plain label.
pub(crate) fn check(generated: &[String], shown: &BTreeMap<String, String>) -> Option<Code> {
    let sound = shown
        .iter()
        .all(|(name, label)| generated.contains(name) && plain(label));
    (!sound).then_some(Code::ShownNotPermitted)
}
