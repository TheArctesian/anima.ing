//! krfb's configuration file `krfbrc`, a `KConfig` INI file (LVS-004). The daemon changes only the
//! keys of the group `[Security]` that it owns and keeps each other line as it is.

use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use zeroize::Zeroizing;

use super::obscure::obscure;
use crate::config::private_file::{self, PrivateFileError};

const GROUP: &str = "[Security]";
const DESKTOP: &str = "desktopPassword";
const UNATTENDED: &str = "unattendedPassword";

/// The name of the copy of the file before the daemon's last change, beside it.
pub const BACKUP: &str = "krfbrc.anima-backup";

/// `text` with the password of krfb set to `password` and the keys that let krfb use it with
/// no wallet and no invitation; each other line is kept.
#[must_use]
pub fn with_password(text: &str, password: &str) -> Zeroizing<String> {
    let obscured = obscure(password);
    let owned: [(&str, &str); 4] = [
        ("noWallet", "true"),
        ("allowUnattendedAccess", "true"),
        (DESKTOP, &obscured),
        (UNATTENDED, &obscured),
    ];
    let mut out = Zeroizing::new(String::with_capacity(text.len() + 128));
    let mut written = [false; 4];
    let mut in_group = false;
    let mut seen_group = false;
    for line in text.lines() {
        if is_header(line) {
            if in_group {
                add_missing(&mut out, &owned, &mut written);
            }
            in_group = line.trim() == GROUP;
            seen_group |= in_group;
        } else if in_group && let Some(index) = owned_key(line, &owned) {
            if !written[index] {
                push_entry(&mut out, owned[index]);
                written[index] = true;
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    if in_group {
        add_missing(&mut out, &owned, &mut written);
    }
    if !seen_group {
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
        out.push_str(GROUP);
        out.push('\n');
        add_missing(&mut out, &owned, &mut written);
    }
    out
}

/// The desktop password that `text` holds, read as krfb reads it; `None` when it holds none.
#[must_use]
pub fn stored_password(text: &str) -> Option<Zeroizing<String>> {
    let mut in_group = false;
    for line in text.lines() {
        if is_header(line) {
            in_group = line.trim() == GROUP;
        } else if in_group
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == DESKTOP
            && !value.is_empty()
        {
            return Some(obscure(value));
        }
    }
    None
}

/// Reads the file at `path`; an absent file is empty.
///
/// # Errors
/// The read error of a file that exists.
pub fn read(path: &Path) -> io::Result<Zeroizing<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Zeroizing::new(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Zeroizing::default()),
        Err(error) => Err(error),
    }
}

/// Copies the file at `path` to [`BACKUP`] when it exists, then replaces it with `text` by a
/// rename, mode 0600.
///
/// # Errors
/// [`PrivateFileError`] of the copy, the write or the rename.
pub fn replace(path: &Path, text: &str) -> Result<(), PrivateFileError> {
    let (Some(dir), Some(name)) = (
        path.parent(),
        path.file_name().and_then(|name| name.to_str()),
    ) else {
        return Err(PrivateFileError::Io(io::ErrorKind::InvalidInput.into()));
    };
    std::fs::create_dir_all(dir)?;
    if path.exists() {
        let backup = dir.join(BACKUP);
        std::fs::copy(path, &backup)?;
        std::fs::set_permissions(&backup, std::fs::Permissions::from_mode(0o600))?;
    }
    private_file::write(dir, name, text.as_bytes())
}

fn is_header(line: &str) -> bool {
    line.trim_start().starts_with('[')
}

fn owned_key(line: &str, owned: &[(&str, &str); 4]) -> Option<usize> {
    let (key, _) = line.split_once('=')?;
    let key = key.trim();
    owned.iter().position(|(name, _)| *name == key)
}

fn add_missing(out: &mut String, owned: &[(&str, &str); 4], written: &mut [bool; 4]) {
    // New keys go before the blank lines that end the group.
    let kept = out.trim_end_matches('\n').len();
    let tail = out.len() - kept;
    let blank = tail.saturating_sub(1);
    out.truncate(kept + usize::from(tail > 0));
    for (index, entry) in owned.iter().enumerate() {
        if !written[index] {
            push_entry(out, *entry);
            written[index] = true;
        }
    }
    out.push_str(&"\n".repeat(blank));
}

fn push_entry(out: &mut String, (key, value): (&str, &str)) {
    out.push_str(key);
    out.push('=');
    out.push_str(value);
    out.push('\n');
}
