//! Bounded chunks for a single person-authored native prompt (TH232).
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
pub const MAX_PARTS: usize = 32;
pub const CHUNK: u64 = 384 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub name: String,
    pub mime: String,
    pub size: u64,
    pub offset: u64,
    pub bytes: String,
}

impl Part {
    #[must_use]
    pub fn valid(&self) -> bool {
        !self.name.is_empty()
            && self.name.len() <= 512
            && !self.name.contains(char::is_control)
            && self.mime.len() <= 128
            && !self.mime.contains(char::is_control)
            && self.size <= super::most_bytes(&self.mime)
            && self.size <= 12 * 1024 * 1024
            && self.offset < self.size
            && self.offset.is_multiple_of(CHUNK)
            && self.bytes.len() <= 524_288
            && STANDARD.decode(&self.bytes).is_ok_and(|bytes| {
                u64::try_from(bytes.len()).ok() == Some((self.size - self.offset).min(CHUNK))
            })
    }
}

#[must_use]
pub fn complete(parts: &[Part]) -> bool {
    if !(1..=MAX_PARTS).contains(&parts.len()) {
        return false;
    }
    let mut offset = 0;
    let mut first = &parts[0];
    for part in parts {
        if offset == 0 {
            first = part;
        }
        if part.offset != offset
            || (part.size, &part.name, &part.mime) != (first.size, &first.name, &first.mime)
            || !part.valid()
        {
            return false;
        }
        offset += CHUNK;
        if offset >= first.size {
            offset = 0;
        }
    }
    offset == 0
}
