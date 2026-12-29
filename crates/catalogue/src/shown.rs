//! The generated variables that a person types (OD-HOST-127, task H288): each one is generated,
//! and its label is a short plain text that Hosting shows beside its value.

use std::collections::BTreeMap;

use crate::{Code, fields::is_plain};

/// The most characters of a label.
const LONGEST: usize = 60;

/// Each variable of `shown` is generated, with a plain label.
pub(crate) fn check(generated: &[String], shown: &BTreeMap<String, String>) -> Option<Code> {
    let sound = shown
        .iter()
        .all(|(name, label)| generated.contains(name) && is_plain(label, LONGEST));
    (!sound).then_some(Code::ShownNotPermitted)
}
