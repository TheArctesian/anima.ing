//! The place of a run (K12 Sections 7.1 and 7.6): a home in the memory file system `/runs` and a
//! workspace in `work/`, each named by 128 random bits, mode `0700`, made and deleted by a child
//! as the run user. The names go to no log. The sign-in and the git token reach the child through
//! a pipe, never an argument or the environment, and the child writes them with `O_NOFOLLOW` and
//! `O_EXCL`, mode `0600`.
//!
//! The helper half ([`prepare`], [`clean`]) runs in the child; the supervisor half checks the
//! result by name: `/runs` and `work/` are `1733`, so no user can list them.

use std::{
    fs::{DirBuilder, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    path::Path,
};

use anima_runner_channel::{
    message::Program,
    secret::{GIT_TOKEN_LARGEST, SIGN_IN_LARGEST},
};
use zeroize::Zeroizing;

/// The file in the home that holds the git token for `anima-runner credential`.
pub const GIT_TOKEN_FILE: &str = ".anima-git-token";

/// A fresh name of 128 random bits, as 32 lower-case hex digits.
///
/// # Errors
/// The OS random source failed.
pub fn fresh_name() -> io::Result<String> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| io::ErrorKind::Other)?;
    Ok(hex(&bytes))
}

/// `bytes` as lower-case hex digits.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    text
}

/// A name that [`fresh_name`] can give: nothing else is joined to a folder.
#[must_use]
pub fn plain_name(name: &str) -> bool {
    name.len() == 32
        && name
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// The login file of a program in its home (the paths of `login_file` of TH204).
#[must_use]
pub const fn login_file(program: Program) -> &'static str {
    match program {
        Program::ClaudeCode => ".claude/.credentials.json",
        Program::Codex => ".codex/auth.json",
    }
}

/// Reads one part of the pipe: a 4-byte big-endian length, at most `largest`, then the bytes.
fn part(input: &mut impl Read, largest: usize) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut header = [0_u8; 4];
    input.read_exact(&mut header)?;
    let length =
        usize::try_from(u32::from_be_bytes(header)).map_err(|_| io::ErrorKind::InvalidData)?;
    if length > largest {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = Zeroizing::new(vec![0_u8; length]);
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// The bytes that the supervisor writes into the pipe: the sign-in, then the git token or
/// nothing.
#[must_use]
pub fn pipe_bytes(sign_in: &[u8], git_token: Option<&str>) -> Zeroizing<Vec<u8>> {
    let token = git_token.map_or(&[][..], str::as_bytes);
    let mut bytes = Zeroizing::new(Vec::with_capacity(8 + sign_in.len() + token.len()));
    for part in [sign_in, token] {
        bytes.extend_from_slice(&u32::try_from(part.len()).unwrap_or(u32::MAX).to_be_bytes());
        bytes.extend_from_slice(part);
    }
    bytes
}

fn private_folder(path: &Path) -> io::Result<()> {
    DirBuilder::new().mode(0o700).create(path)
}

fn private_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// The two names of a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    pub home: String,
    pub workspace: String,
}

/// The helper `prepare`, as the run user: makes the home and the workspace, writes the login
/// file and the git token from `input`, and gives the two names.
///
/// # Errors
/// An I/O error; what it made stays for [`clean`].
pub fn prepare(
    program: Program,
    runs: &Path,
    work: &Path,
    input: &mut impl Read,
) -> io::Result<Names> {
    let sign_in = part(input, SIGN_IN_LARGEST)?;
    let token = part(input, GIT_TOKEN_LARGEST)?;
    if sign_in.is_empty() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let names = Names {
        home: fresh_name()?,
        workspace: fresh_name()?,
    };
    let home = runs.join(&names.home);
    private_folder(&home)?;
    let login = home.join(login_file(program));
    if let Some(parent) = login.parent().filter(|parent| *parent != home) {
        private_folder(parent)?;
    }
    private_file(&login, &sign_in)?;
    if !token.is_empty() {
        private_file(&home.join(GIT_TOKEN_FILE), &token)?;
    }
    private_folder(&work.join(&names.workspace))?;
    Ok(names)
}

/// What the helper `clean` deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deleted {
    pub home: bool,
    pub workspace: bool,
}

fn delete(folder: &Path, name: &str) -> bool {
    if !plain_name(name) {
        return false;
    }
    match std::fs::remove_dir_all(folder.join(name)) {
        Ok(()) => true,
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    }
}

/// The helper `clean`, as the run user: deletes the home and the workspace of `names`.
#[must_use]
pub fn clean(runs: &Path, work: &Path, names: &Names) -> Deleted {
    Deleted {
        home: delete(runs, &names.home),
        workspace: delete(work, &names.workspace),
    }
}

/// The supervisor's check after `clean`: the folder `name` is not in `folder`. It checks by name:
/// `/runs` and `work/` are `1733`, so no user can list them.
#[must_use]
pub fn absent(folder: &Path, name: &str) -> bool {
    plain_name(name)
        && matches!(std::fs::symlink_metadata(folder.join(name)), Err(error) if error.kind() == io::ErrorKind::NotFound)
}

/// Neither folder of `names` is left.
#[must_use]
pub fn gone(runs: &Path, work: &Path, names: &Names) -> bool {
    absent(runs, &names.home) && absent(work, &names.workspace)
}

#[cfg(test)]
mod tests;
