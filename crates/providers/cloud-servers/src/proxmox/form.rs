//! The form of the values that a person types.

use std::net::Ipv6Addr;

use crate::FieldFault;

const PORT: u16 = 8006;

/// `https://host:port`, with nothing after it, from what the person typed.
pub fn address(url: &str) -> Result<String, FieldFault> {
    let fault = |rule| FieldFault { key: "url", rule };
    let rest = (url.get(..8))
        .filter(|scheme| scheme.eq_ignore_ascii_case("https://"))
        .map(|_| &url[8..])
        .ok_or_else(|| fault("must start with https://"))?;
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    if rest.contains(['/', '?', '#', '@', '\\']) {
        return Err(fault("must be only https://, the host and the port"));
    }
    let (host, port) = match rest.rfind(':') {
        // The last colon of an IPv6 address without a port is inside its brackets.
        Some(at) if !rest.ends_with(']') => (&rest[..at], Some(&rest[at + 1..])),
        _ => (rest, None),
    };
    if !is_host(host) {
        return Err(fault("must have the name or the address of a host"));
    }
    let port = match port {
        None => PORT,
        Some(port) => (port.parse().ok())
            .filter(|number: &u16| *number > 0 && port.bytes().all(|byte| byte.is_ascii_digit()))
            .ok_or_else(|| fault("must have a port from 1 to 65535"))?,
    };
    Ok(format!("https://{}:{port}", host.to_ascii_lowercase()))
}

fn is_host(host: &str) -> bool {
    if let Some(inside) = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        return inside.parse::<Ipv6Addr>().is_ok();
    }
    let label = |label: &str| {
        let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
        (1..=63).contains(&label.len())
            && label.bytes().all(plain)
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    host.len() <= 253 && host.split('.').all(label)
}

/// `user@realm!tokenid=secret`.
pub fn token(token: &str) -> Result<&str, FieldFault> {
    let name = |text: &str| {
        !text.is_empty()
            && (text.bytes()).all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    };
    let parts = token.split_once('!').and_then(|(user, rest)| {
        let (user, realm) = user.rsplit_once('@')?;
        let (id, secret) = rest.split_once('=')?;
        Some((user, realm, id, secret))
    });
    match parts {
        Some((user, realm, id, secret))
            if !user.is_empty()
                && !user.contains('=')
                && name(realm)
                && name(id)
                && name(secret) =>
        {
            Ok(token)
        }
        _ => Err(FieldFault {
            key: "token",
            rule: "must be user@realm!tokenid=secret",
        }),
    }
}

/// 64 hexadecimal digits, or 32 pairs with a colon between them.
pub fn fingerprint(text: &str) -> Result<[u8; 32], FieldFault> {
    read_fingerprint(text).ok_or(FieldFault {
        key: "fingerprint",
        rule: "must be a SHA-256 fingerprint: 32 pairs of hexadecimal digits",
    })
}

fn read_fingerprint(text: &str) -> Option<[u8; 32]> {
    let digits = if text.contains(':') {
        let pairs: Vec<&str> = text.split(':').collect();
        pairs.iter().all(|pair| pair.len() == 2).then_some(())?;
        pairs.concat()
    } else {
        text.to_owned()
    };
    if digits.len() != 64 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0; 32];
    for (at, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&digits[at * 2..at * 2 + 2], 16).ok()?;
    }
    Some(bytes)
}
