//! The reply to the fetch of one custom social preview: a copy only of an image whose first
//! bytes are PNG, JPEG, GIF or WebP (PRO-074; K-E1 Section 1a).

use source_exchange::{Body, Normalised, Response};

use super::copy_key;
use crate::problem::problem;
use crate::record::{Image, Record};
use crate::state::Slice;

/// The media type that the first bytes of `bytes` prove; `None` for anything else, an SVG
/// included.
pub(crate) fn media_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()) {
        Some("image/webp")
    } else {
        None
    }
}

/// Each outcome moves the run on. Bytes that are no image, or too many, delete the copy; a
/// reply that is not 2xx keeps it, and the next run asks again.
pub(super) fn normalise(response: &Response<'_>, slice: &Slice) -> Normalised<Record> {
    let mut next = slice.clone();
    let fetch = next.fetches.remove(0);
    let url = next.volatile.remove(&fetch.id);
    let clear = Record::Preview {
        external_id: fetch.id.clone(),
        image: None,
    };
    let (records, problems) = match (response.status, response.body) {
        (200..=299, Body::Read(bytes)) => {
            if let Some(media_type) = media_type(bytes) {
                if let Some(url) = url {
                    next.copies
                        .insert(fetch.id.clone(), copy_key(&url).to_owned());
                }
                let image = Image {
                    media_type,
                    bytes: bytes.to_vec(),
                };
                let record = Record::Preview {
                    external_id: fetch.id,
                    image: Some(image),
                };
                (vec![record], Vec::new())
            } else {
                next.copies.remove(&fetch.id);
                let words = "the social preview is not a PNG, JPEG, GIF or WebP image";
                (
                    vec![clear],
                    vec![problem("preview_not_an_image", &fetch.name, words)],
                )
            }
        }
        (200..=299, Body::TooLarge) => {
            next.copies.remove(&fetch.id);
            let words = "the social preview is larger than the hub keeps (1 MiB)";
            (
                vec![clear],
                vec![problem("preview_too_large", &fetch.name, words)],
            )
        }
        _ => {
            let words = "GitHub did not give the image of the social preview";
            (
                Vec::new(),
                vec![problem("preview_unavailable", &fetch.name, words)],
            )
        }
    };
    next.settle();
    Normalised {
        records,
        state: next.to_value(),
        problems,
    }
}
