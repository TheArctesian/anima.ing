//! The oldest release this node may stage: never below the system it runs or a release it staged.
#[cfg(test)]
mod tests;

use crate::{Error, Result};

/// A release that this node runs or staged, with its system when the node knows it.
pub struct Known<'a> {
    pub version: &'a str,
    pub system: Option<&'a str>,
}

/// Refuse a release older than any known one, or a different system under a known version.
/// Versions are 14-digit UTC times, so text order is time order.
pub fn admit(version: &str, system: &str, known: &[Known<'_>]) -> Result<()> {
    for release in known {
        if version < release.version {
            return Err(Error::Refused(
                "The server offered an older release. It will not replace this system.",
            ));
        }
        if version == release.version && release.system.is_some_and(|known| known != system) {
            return Err(Error::Refused(
                "The server offered a different system for a release this node already has. It will not replace this system.",
            ));
        }
    }
    Ok(())
}
