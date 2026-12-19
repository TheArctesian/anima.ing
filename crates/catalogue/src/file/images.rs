//! The images of one Compose file of a recipe against the list of its entry (R-233).

use compose_rules::Node;

use super::services;
use crate::{Code, entry::Anima};

fn is_pinned(image: &str) -> bool {
    let Some((repository, digest)) = image.split_once('@') else {
        return false;
    };
    let hex = digest.strip_prefix("sha256:").unwrap_or_default();
    let tagless = !repository
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .contains(':');
    compose_rules::forms::is_image(image)
        && tagless
        && hex.len() == 64
        && hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Each image is pinned and in the list of the entry. That each image of the list is used is a
/// check of the recipe, whose forms can use different images.
pub(super) fn images(anima: &Anima, document: &Node) -> Vec<Code> {
    let used: Vec<(&str, Option<&str>)> = services(document)
        .iter()
        .map(|(name, service)| (name.as_str(), service.get("image").and_then(Node::text)))
        .collect();
    let mut codes = Vec::new();
    let pinned = used
        .iter()
        .map(|(_, image)| image.unwrap_or_default())
        .chain(anima.images.iter().map(|listed| listed.image.as_str()))
        .all(is_pinned);
    if !pinned {
        codes.push(Code::ImageNotPinned);
    }
    let listed = used.iter().all(|(service, image)| {
        anima
            .images
            .iter()
            .any(|listed| listed.service == *service && Some(listed.image.as_str()) == *image)
    });
    if !listed {
        codes.push(Code::ImageNotListed);
    }
    codes
}

/// Each image of the list of the entry is the image of a service of `used`.
pub(crate) fn each_image_used(anima: &Anima, used: &[(String, String)]) -> bool {
    anima.images.iter().all(|listed| {
        used.iter()
            .any(|(service, image)| *service == listed.service && *image == listed.image)
    })
}

pub(super) fn used(document: &Node) -> Vec<(String, String)> {
    services(document)
        .iter()
        .filter_map(|(name, service)| {
            let image = service.get("image").and_then(Node::text)?;
            Some((name.clone(), image.to_owned()))
        })
        .collect()
}
