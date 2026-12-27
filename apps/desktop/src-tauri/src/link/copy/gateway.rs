//! The gateway program, beside each copy of the link: the link starts it for a direct session (K4 Section 15.3).

use std::path::{Path, PathBuf};

use super::super::LinkError;

const PROGRAM: &str = if cfg!(windows) {
    "anima-gateway.exe"
} else {
    "anima-gateway"
};

pub fn beside(link: &Path) -> PathBuf {
    link.with_file_name(PROGRAM)
}

/// Copies the gateway that the app carries to the copy `link`. The link looks for it at each session, so its unit
/// needs no restart. A development run can carry a link with no gateway: then there is nothing to copy.
pub fn place(carried_link: &Path, link: &Path) -> Result<(), LinkError> {
    let (carried, destination) = (beside(carried_link), beside(link));
    if !carried.is_file() || super::same(&carried, &destination) {
        return Ok(());
    }
    super::put(&carried, &destination)
}
