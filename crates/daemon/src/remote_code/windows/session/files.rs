use agent_threads::{
    control::attach::{
        self,
        remote::{self, Part},
    },
    drive::{Attached, Attachment, Prompt},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::{io::Write as _, path::Path};
use uuid::Uuid;

pub(super) fn prepare(
    folder: &Path,
    text: String,
    files: Option<Uuid>,
    parts: &[Part],
) -> Option<Prompt> {
    let mut prompt = Prompt::plain(&text);
    if files.is_none() {
        return parts.is_empty().then_some(prompt);
    }
    if !remote::complete(parts) {
        return None;
    }
    let mut bytes = Vec::new();
    for part in parts {
        STANDARD.decode_vec(&part.bytes, &mut bytes).ok()?;
        if u64::try_from(bytes.len()).ok()? != part.size {
            continue;
        }
        let name = attach::shown_name(&part.name);
        let path = folder.join(attach::stored_name(Uuid::now_v7(), &name, &part.mime));
        let kind = if let Some(kind) = attach::ImageKind::of_mime(&part.mime) {
            if attach::ImageKind::of_bytes(&bytes)? != kind {
                return None;
            }
            Attached::Image {
                kind,
                inline: Some(STANDARD.encode(&bytes)),
            }
        } else {
            Attached::File
        };
        let mut file = anima_windows::files::create_new(&path).ok()?;
        file.write_all(&bytes).ok()?;
        file.sync_all().ok()?;
        prompt.attachments.push(Attachment { name, path, kind });
        bytes.clear();
    }
    Some(prompt)
}
