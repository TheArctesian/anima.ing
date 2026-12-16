//! Keep the producer's claim separate from the one runnable image for a target.
use super::{Claim, Error, Image, Platform, Result, checked, invalid, provenance};
use serde_json::Value;
use std::io::{Read, Seek};

/// Metadata only. Neither the source commit nor permission to run the image is verified.
#[derive(Debug, PartialEq, Eq)]
pub struct Selection {
    /// The verified producer claim, which may be an image index.
    pub claimed: Image,
    /// The runnable manifest under that claim. For a direct claim the digests coincide.
    pub manifest_digest: String,
}

/// Require a unique Linux manifest for the exact target across the entire reachable graph.
/// This also checks that the selected manifest belongs to the producer's claimed subtree.
/// As with [`super::verify`], callers must keep the archive stable through verification.
///
/// # Errors
/// Invalid archive, unsupported target, unrecognized attachment, or missing or ambiguous image.
pub fn verify_target(
    archive: &mut (impl Read + Seek),
    claim: Claim<'_>,
    platform: &Platform,
) -> Result<Selection> {
    if platform.os != "linux" || !matches!(platform.architecture.as_str(), "amd64" | "arm64") {
        return invalid();
    }
    let mut target = Target {
        platform: platform.clone(),
        digest: None,
    };
    let (verified, _) = checked(archive, claim, Some(&mut target))?;
    if !verified.image.platforms.contains(platform) {
        return invalid();
    }
    Ok(Selection {
        claimed: verified.image,
        manifest_digest: target.digest.ok_or(Error::Invalid)?,
    })
}

pub(super) struct Target {
    platform: Platform,
    digest: Option<String>,
}

impl Target {
    pub(super) fn observe(
        &mut self,
        descriptor: &Value,
        manifest: &Value,
        platform: Option<&Platform>,
    ) -> Result<()> {
        let Some(platform) = platform else {
            // Do not let a generic attachment marker hide a second filesystem image.
            if provenance::is_attestation(descriptor)
                && manifest["layers"].as_array().is_some_and(|layers| {
                    !layers.is_empty()
                        && layers
                            .iter()
                            .all(|layer| layer["mediaType"] == "application/vnd.in-toto+json")
                })
            {
                return Ok(());
            }
            return invalid();
        };
        if platform.os == self.platform.os && platform.architecture == self.platform.architecture {
            let digest = descriptor["digest"].as_str().ok_or(Error::Invalid)?;
            // Variants require an exact match. Never choose by descriptor order.
            if platform != &self.platform || self.digest.as_deref().is_some_and(|old| old != digest)
            {
                return invalid();
            }
            self.digest = Some(digest.to_owned());
        }
        Ok(())
    }
}
