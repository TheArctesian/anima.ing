//! Display only Docker identities from the typed container inventory fields.

pub(super) fn container(value: &str) -> bool {
    value.len() <= 255 && component(value, u8::is_ascii_alphanumeric)
}

fn component(value: &str, start: impl FnOnce(&u8) -> bool) -> bool {
    value.as_bytes().first().is_some_and(start)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

pub(super) fn id(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(super) fn image(value: &str) -> bool {
    if value.len() > 512 {
        return false;
    }
    let name = match value.split_once('@') {
        Some((name, digest)) if digest.strip_prefix("sha256:").is_some_and(|hex| id(hex)) => name,
        Some(_) => return false,
        None => value,
    };
    let mut path = name.split('/').enumerate().peekable();
    while let Some((index, part)) = path.next() {
        if path.peek().is_none() {
            return part.split_once(':').map_or_else(
                || container(part),
                |(repository, tag)| {
                    container(repository)
                        && component(tag, |byte| byte.is_ascii_alphanumeric() || *byte == b'_')
                },
            );
        }
        if !part.split_once(':').map_or_else(
            || container(part),
            |(host, port)| {
                index == 0
                    && container(host)
                    && !port.is_empty()
                    && port.bytes().all(|byte| byte.is_ascii_digit())
            },
        ) {
            return false;
        }
    }
    false
}
