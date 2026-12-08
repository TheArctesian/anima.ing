//! Decide how to continue a partial archive from the server's answer; never trust its lengths.
#[cfg(test)]
mod tests;

#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    /// Write the body after the bytes already kept.
    Append,
    /// The server sent the whole archive: drop the kept bytes and write the body from the start.
    Restart,
    /// The answer does not continue this archive: drop the kept bytes and stop.
    Refuse,
}

/// `kept` bytes are on disk of an archive of `total` bytes; the server answered `status`.
pub fn plan(kept: u64, total: u64, status: u16, content_range: Option<&str>) -> Plan {
    match status {
        200 => {
            if kept == 0 {
                Plan::Append
            } else {
                Plan::Restart
            }
        }
        206 if kept > 0
            && total > 0
            && content_range.and_then(parse) == Some((kept, total - 1, total)) =>
        {
            Plan::Append
        }
        _ => Plan::Refuse,
    }
}

/// Parse `bytes <first>-<last>/<length>` exactly: decimal digits only, no spaces or signs.
fn parse(value: &str) -> Option<(u64, u64, u64)> {
    let rest = value.strip_prefix("bytes ")?;
    let (range, length) = rest.split_once('/')?;
    let (first, last) = range.split_once('-')?;
    let (first, last, length) = (number(first)?, number(last)?, number(length)?);
    (first <= last && last < length).then_some((first, last, length))
}

fn number(text: &str) -> Option<u64> {
    if text.is_empty() || text.len() > 20 || !text.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}
