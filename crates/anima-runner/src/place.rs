//! The place of a run (K12 Sections 7.1 and 7.6): a home in the memory file system `/runs` and a
//! workspace in `work/`, each named by 128 random bits, mode `0700`, made and deleted by a child
//! as the run user. The names go to no log. The login file and the git token reach the child through
//! a pipe, never an argument or the environment, and the child writes them with `O_NOFOLLOW` and
//! `O_EXCL`, mode `0600`.
//!
//! The helper half ([`prepare`], [`clean`], [`read_sign_in`]) runs in the child; the supervisor
//! half checks the result by name: `/runs` and `work/` are `1733`, so no user can list them.

use std::{
    fs::{DirBuilder, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    path::Path,
};

use anima_runner_channel::{
    message::Program,
    secret::{GIT_TOKEN_LARGEST, SIGN_IN_LARGEST, one_object},
};
use rustix::{
    fd::OwnedFd,
    fs::{FileType, Mode, OFlags, fstat, openat},
};
use zeroize::Zeroizing;

use crate::api_key;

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

/// The bytes that the supervisor writes into the pipe: the login file, or nothing for a program that
/// reads an API key elsewhere ([`crate::api_key`]), then the git token or nothing.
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
/// file and the git token that `input` holds, and gives the two names.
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
    if sign_in.is_empty() && !api_key::in_environment(program) {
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
    if !sign_in.is_empty() {
        private_file(&login, &sign_in)?;
    }
    if !token.is_empty() {
        private_file(&home.join(GIT_TOKEN_FILE), &token)?;
    }
    private_folder(&work.join(&names.workspace))?;
    Ok(names)
}

/// The helper `login-home`, as the login user: makes an empty home with the folder of the login
/// file of `program`, for a sign-in of the hub (K12 Section 8.4), and gives its name.
///
/// # Errors
/// An I/O error.
pub fn login_home(program: Program, runs: &Path) -> io::Result<String> {
    let name = fresh_name()?;
    let home = runs.join(&name);
    private_folder(&home)?;
    if let Some(parent) = home.join(login_file(program)).parent() {
        private_folder(parent)?;
    }
    Ok(name)
}

/// The helper `login-clean`, as the login user: deletes the home `home`; whether it is gone.
#[must_use]
pub fn login_clean(runs: &Path, home: &str) -> bool {
    delete(runs, home)
}

/// The helper `renew-token`, as the run user: replaces the git token of the home `home` with the
/// token from `input` (K12 Section 7.4). It writes a new file with a fresh name, `O_EXCL` and
/// `O_NOFOLLOW`, mode `0600`, then renames it over the old one, so git never reads half a token and
/// a link that the run left is replaced, never followed.
///
/// # Errors
/// An I/O error, or `InvalidData` for a name that [`fresh_name`] cannot give or an empty token.
pub fn renew_token(runs: &Path, home: &str, input: &mut impl Read) -> io::Result<()> {
    if !plain_name(home) {
        return Err(refused());
    }
    let mut token = Zeroizing::new(Vec::with_capacity(GIT_TOKEN_LARGEST + 1));
    input
        .take(u64::try_from(GIT_TOKEN_LARGEST + 1).unwrap_or(u64::MAX))
        .read_to_end(&mut token)?;
    if token.is_empty() || token.len() > GIT_TOKEN_LARGEST {
        return Err(refused());
    }
    let home = runs.join(home);
    let fresh = home.join(format!("{GIT_TOKEN_FILE}.{}", fresh_name()?));
    if let Err(error) = private_file(&fresh, &token) {
        drop(std::fs::remove_file(&fresh));
        return Err(error);
    }
    std::fs::rename(&fresh, home.join(GIT_TOKEN_FILE))
}

fn refused() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

/// Opens `name` in `folder` and never follows a link.
fn open_in(folder: &OwnedFd, name: &str, flags: OFlags) -> io::Result<OwnedFd> {
    let flags = flags | OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NOCTTY;
    Ok(openat(folder, name, flags, Mode::empty())?)
}

/// The helper `read-sign-in`, as the run user: the login file of `program` in the home `home`,
/// with the checks of K8 Section 14.4 steps 4 to 6 (K12 Section 8.2). Each folder and the file are
/// opened with `O_NOFOLLOW` from the one before, so a link that the run left leads nowhere. The
/// file must be a regular file of this user, mode `0600`, with one link, of 1 byte to 64 KiB, and
/// one JSON object; `O_NONBLOCK` keeps a FIFO from holding the helper.
///
/// # Errors
/// An I/O error, or `InvalidData` when a check fails. The error holds no byte of the file.
pub fn read_sign_in(program: Program, runs: &Path, home: &str) -> io::Result<Zeroizing<Vec<u8>>> {
    if !plain_name(home) {
        return Err(refused());
    }
    let runs = rustix::fs::open(
        runs,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    let mut parts: Vec<&str> = login_file(program).split('/').collect();
    let file = parts.pop().ok_or_else(refused)?;
    let mut folder = open_in(&runs, home, OFlags::DIRECTORY)?;
    for part in parts {
        folder = open_in(&folder, part, OFlags::DIRECTORY)?;
    }
    let login = open_in(&folder, file, OFlags::NONBLOCK)?;
    let stat = fstat(&login)?;
    let size = usize::try_from(stat.st_size).map_err(|_| refused())?;
    let holds = FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile
        && stat.st_uid == rustix::process::getuid().as_raw()
        && stat.st_mode & 0o7777 == 0o600
        && stat.st_nlink == 1
        && (1..=SIGN_IN_LARGEST).contains(&size);
    if !holds {
        return Err(refused());
    }
    let mut bytes = Zeroizing::new(Vec::with_capacity(SIGN_IN_LARGEST + 64));
    std::fs::File::from(login)
        .take(u64::try_from(SIGN_IN_LARGEST + 1).unwrap_or(u64::MAX))
        .read_to_end(&mut bytes)?;
    if bytes.len() > SIGN_IN_LARGEST || bytes.is_empty() || !one_object(&bytes) {
        return Err(refused());
    }
    Ok(bytes)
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
