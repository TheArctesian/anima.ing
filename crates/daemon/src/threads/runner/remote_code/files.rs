//! Only after ordinary K10 receipt admission. Never fall back to sending text alone.
use super::super::{
    Runner,
    attachments::{Attachments, NewFile},
    calls::send::Sender,
    socket,
};
use crate::remote_code::command::Delivered;
use agent_threads::control::{
    Action, Refusal,
    attach::remote::{Part, complete},
};
use uuid::Uuid;

fn unavailable() -> Refusal {
    Refusal::CannotAttach {
        said: "The remote files could not be attached.".into(),
    }
}

impl Runner {
    pub(super) async fn send_remote(
        &mut self,
        command: &Delivered,
        (text, files): (&str, Option<Uuid>),
        back: socket::Caller,
    ) -> Result<(), Refusal> {
        let thread = command.thread;
        let mut attachments = Vec::new();
        let sender = match files {
            Some(id) if !id.is_nil() => {
                if stage(&mut self.attached, thread, &command.parts, &mut attachments).is_err() {
                    discard(&mut self.attached, thread, &attachments);
                    return Err(unavailable());
                }
                Sender::RemoteFiles
            }
            None if command.parts.is_empty() => Sender::Agent,
            _ => return Err(unavailable()),
        };
        let action = Action::Send {
            thread,
            text: text.to_owned(),
            attachments: attachments.clone(),
            skills: Vec::new(),
        };
        let result = self.send(action, back, sender).await;
        if result.is_err() && !attachments.is_empty() {
            discard(&mut self.attached, thread, &attachments);
        }
        result
    }
}

fn discard(store: &mut Attachments, thread: Uuid, ids: &[Uuid]) {
    for &id in ids {
        let _ = store.drop_file(thread, id);
    }
}

fn stage(
    store: &mut Attachments,
    thread: Uuid,
    parts: &[Part],
    ids: &mut Vec<Uuid>,
) -> Result<(), Refusal> {
    if !complete(parts) {
        return Err(Refusal::BadValue);
    }
    for chunk in parts {
        if chunk.offset == 0 {
            let file = NewFile {
                name: &chunk.name,
                mime: &chunk.mime,
                size: chunk.size,
            };
            ids.push(store.begin(thread, file)?);
        }
        let id = *ids.last().ok_or(Refusal::BadValue)?;
        store.add(thread, id, &chunk.bytes)?;
    }
    if !ids.iter().all(|id| store.complete(*id)) {
        return Err(Refusal::BadValue);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_threads::{control::attach::remote::CHUNK, drive::Program};
    use base64::{Engine as _, engine::general_purpose::STANDARD};

    fn part(size: u64, offset: u64, bytes: &[u8]) -> Part {
        Part {
            name: "report.txt".into(),
            mime: "text/plain".into(),
            size,
            offset,
            bytes: STANDARD.encode(bytes),
        }
    }

    #[test]
    fn delivered_prompt_preserves_batch_and_parts_across_the_wire() {
        let batch = Uuid::now_v7();
        let wire = serde_json::json!({
            "id": "photo", "device": Uuid::now_v7(), "account": Uuid::now_v7(),
            "thread": Uuid::now_v7(), "launch": Uuid::now_v7(),
            "payload": {"kind":"prompt", "prompt":"Read this", "files":batch},
            "parts": [part(1, 0, b"x")]
        });
        let command: Delivered = serde_json::from_value(wire).unwrap();
        assert!(matches!(
            command.payload,
            crate::remote_code::command::Payload::Prompt { files: Some(id), .. } if id == batch
        ));
        assert!(complete(&command.parts));
        assert_eq!(command.parts[0].bytes, "eA==");
    }

    #[test]
    fn native_prompt_parts_must_be_complete_ordered_and_bound_to_the_thread() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Attachments::at(root.path());
        let thread = Uuid::now_v7();
        let bytes = vec![42; usize::try_from(CHUNK).unwrap()];
        let mut parts = vec![part(CHUNK + 1, 0, &bytes)];
        let mut ids = Vec::new();
        assert!(stage(&mut store, thread, &parts, &mut ids).is_err());
        assert_eq!(ids, Vec::<Uuid>::new());
        parts.push(part(CHUNK + 1, CHUNK, b"!"));
        parts.swap(0, 1);
        assert!(stage(&mut store, thread, &parts, &mut ids).is_err());
        parts.swap(0, 1);
        parts.push(part(1, 0, b"x"));
        stage(&mut store, thread, &parts, &mut ids).unwrap();
        assert_eq!(ids.len(), 2);
        assert!(store.take(Uuid::now_v7(), &ids, Program::Codex).is_err());
        let files = store.take(thread, &ids, Program::Codex).unwrap();
        let mut expected = bytes;
        expected.push(b'!');
        assert_eq!(std::fs::read(&files[0].path).unwrap(), expected);
        assert_eq!(std::fs::read(&files[1].path).unwrap(), b"x");
        assert!(store.take(thread, &ids, Program::Codex).is_err());
    }

    #[test]
    fn phone_image_reaches_claude_as_image() {
        let root = tempfile::tempdir().unwrap();
        let mut store = Attachments::at(root.path());
        let thread = Uuid::now_v7();
        let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x40\0\0\0\x40-the-rest";
        let image = Part {
            name: "image.png".into(),
            mime: "image/png".into(),
            ..part(u64::try_from(png.len()).unwrap(), 0, png)
        };
        let mut ids = Vec::new();
        stage(&mut store, thread, &[image], &mut ids).unwrap();
        let files = store.take(thread, &ids, Program::ClaudeCode).unwrap();
        assert_eq!(files[0].kind.inline(), Some(STANDARD.encode(png).as_str()));
    }
}
