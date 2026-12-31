//! Code signatures on macOS: the link through the Security framework, the daemon itself also through `codesign`, whose `-d` answer is checked again by `--verify`, as the file of a running process can be replaced.

use super::{PeerError, Program};
#[cfg(any(target_os = "macos", test))]
use std::{io, time::Duration};
#[cfg(target_os = "macos")]
use std::{
    io::{Read as _, Seek as _},
    process::{Command, ExitStatus, Stdio},
    time::Instant,
};
#[cfg(any(target_os = "macos", test))]
use tokio::sync::Semaphore;

/// By its full path, as the daemon runs it with an empty environment.
#[cfg(target_os = "macos")]
const CODESIGN: &str = "/usr/bin/codesign";

#[cfg(target_os = "macos")]
const SIGNATURE_LIMIT: Duration = Duration::from_secs(5);

/// The checks of the link that run at one time.
#[cfg(target_os = "macos")]
static CHECKS: Semaphore = Semaphore::const_new(4);

/// The link program's signing identifier. Only an ad hoc signature adds a `-<hex>` suffix, and that one has no Developer ID.
#[cfg_attr(
    all(not(target_os = "macos"), not(test)),
    expect(dead_code, reason = "read only on macOS and by its tests")
)]
const LINK: &str = "anima-link";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamId(String);

impl TeamId {
    /// Only the form of a Team ID, so that no other text goes into a code requirement.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let valid = text.len() == 10
            && text
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit());
        valid.then(|| Self(text.to_owned()))
    }

    /// The same Developer ID requirement that the builder of a release verifies (BLD-083).
    #[must_use]
    pub fn requirement(&self) -> String {
        format!(
            "anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists and \
             certificate leaf[field.1.2.840.113635.100.6.1.13] exists and \
             certificate leaf[subject.OU] = \"{}\"",
            self.0
        )
    }
}

/// Accepted only when `codesign --verify` of the running daemon agrees, so a replaced file is an error, not an unsigned daemon.
#[cfg(target_os = "macos")]
pub(super) fn own_program() -> Result<Program, PeerError> {
    if runs_with_no_developer_id() {
        return Ok(Program::OfTheUser);
    }
    let me = std::process::id().to_string();
    let (shown, text) = codesign_now(&["-d".into(), "--verbose=2".into(), me.clone()])?;
    let program = shown_program(shown, &text).ok_or(PeerError::OwnSignature)?;
    let requirement = format!("-R={}", own_requirement(&program));
    let (verified, _) = codesign_now(&["--verify".into(), requirement, me])?;
    if verified {
        Ok(program)
    } else {
        Err(PeerError::OwnSignature)
    }
}

/// The answer of the kernel for this process, with no `codesign` program: that one reads the whole
/// file of the daemon, and on a busy Mac it can take longer than [`SIGNATURE_LIMIT`] at each try.
/// The framework compares the running code with its file, so a replaced file is `false`, as is
/// each error, and then `codesign` decides.
#[cfg(target_os = "macos")]
fn runs_with_no_developer_id() -> bool {
    use security_framework::os::macos::code_signing::{Flags, SecCode, SecRequirement};
    own_requirement(&Program::OfTheUser)
        .parse::<SecRequirement>()
        .and_then(|requirement| {
            SecCode::for_self(Flags::NONE)?.check_validity(Flags::NONE, &requirement)
        })
        .is_ok()
}

/// Looks at the process anew for each call: a kept answer could be for a process whose number a
/// different program has now.
#[cfg(target_os = "macos")]
pub(super) async fn is_the_link(process: i32, team: &TeamId) -> Result<bool, PeerError> {
    let requirement = link_requirement(LINK, team);
    let check = move || satisfies(process, &requirement);
    answered(SIGNATURE_LIMIT, &CHECKS, check).await
}

/// The answer of `check` within `limit`, the wait for one of `places` included. The check has a
/// thread of its own, which does not hold up the end of the daemon, and keeps its place until it
/// ends, so checks that macOS never answers cannot pile up.
#[cfg(any(target_os = "macos", test))]
async fn answered(
    limit: Duration,
    places: &'static Semaphore,
    check: impl FnOnce() -> bool + Send + 'static,
) -> Result<bool, PeerError> {
    let answer = async {
        let place = places.acquire().await.map_err(io::Error::other)?;
        let (tell, told) = tokio::sync::oneshot::channel();
        std::thread::Builder::new()
            .name("link-signature".to_owned())
            .spawn(move || {
                let _place = place;
                // The caller can have reached its limit; then nobody waits for the answer.
                let _ = tell.send(check());
            })?;
        Ok(told.await.map_err(io::Error::other)?)
    };
    tokio::time::timeout(limit, answer)
        .await
        .unwrap_or(Err(PeerError::SignatureTimeout))
}

/// Whether the running program of `process` is valid, is the program of its file and meets
/// `requirement`. In this process, with no `codesign` program: a daemon in the background of a
/// busy Mac waits seconds for each one that it starts. Each error is `false`.
#[cfg(target_os = "macos")]
fn satisfies(process: i32, requirement: &str) -> bool {
    use security_framework::os::macos::code_signing::{
        Flags, GuestAttributes, SecCode, SecRequirement,
    };
    if process <= 0 {
        return false;
    }
    let mut guest = GuestAttributes::new();
    guest.set_pid(process);
    requirement
        .parse::<SecRequirement>()
        .and_then(|requirement| {
            SecCode::copy_guest_with_attribues(None, &guest, Flags::NONE)?
                .check_validity(Flags::NONE, &requirement)
        })
        .is_ok()
}

/// No signature is read outside macOS, so [`Program::SignedBy`] admits nothing there.
#[cfg(not(target_os = "macos"))]
#[expect(clippy::unused_async, reason = "the same signature as the macOS check")]
pub(super) async fn is_the_link(_process: i32, _team: &TeamId) -> Result<bool, PeerError> {
    Ok(false)
}

#[cfg(target_os = "macos")]
fn codesign_now(args: &[String]) -> io::Result<(bool, String)> {
    let mut command = Command::new(CODESIGN);
    command
        .args(args)
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    let (status, text) = signature_output(&mut command)?;
    Ok((status.success(), text))
}

#[cfg(target_os = "macos")]
fn signature_output(command: &mut Command) -> io::Result<(ExitStatus, String)> {
    // codesign must be able to finish writing before the synchronous caller reads.
    let mut errors = tempfile::tempfile()?;
    let mut child = command.stderr(errors.try_clone()?).spawn()?;
    let end = Instant::now() + SIGNATURE_LIMIT;
    loop {
        if let Some(status) = child.try_wait()? {
            errors.rewind()?;
            let mut text = String::new();
            errors.read_to_string(&mut text)?;
            return Ok((status, text));
        }
        if Instant::now() >= end {
            // The time limit is the caller's error; a failed kill or wait of an ending program adds nothing.
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// `codesign -d` prints on standard error; no Developer ID signature (none, ad hoc, no team) is [`Program::OfTheUser`].
#[cfg_attr(
    all(not(target_os = "macos"), not(test)),
    expect(dead_code, reason = "read only on macOS and by its tests")
)]
fn shown_program(success: bool, shown: &str) -> Option<Program> {
    if !success {
        return shown
            .contains("code object is not signed at all")
            .then_some(Program::OfTheUser);
    }
    let team = shown
        .lines()
        .find_map(|line| line.strip_prefix("TeamIdentifier="))?
        .trim();
    if team == "not set" {
        return Some(Program::OfTheUser);
    }
    TeamId::parse(team).map(Program::SignedBy)
}

/// With no Developer ID, no Apple anchor at all, which fails for a signed daemon whose file shows none.
#[cfg_attr(
    all(not(target_os = "macos"), not(test)),
    expect(dead_code, reason = "read only on macOS and by its tests")
)]
fn own_requirement(program: &Program) -> String {
    match program {
        Program::SignedBy(team) => team.requirement(),
        Program::OfTheUser => "! anchor apple generic".to_owned(),
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn daemon_requirement(process: u32) -> Option<String> {
    let (shown, text) =
        codesign_now(&["-d".into(), "--verbose=4".into(), process.to_string()]).ok()?;
    let identifier = named_identifier(&text, "anima-daemon")?;
    let hash = text.lines().find_map(|line| line.strip_prefix("CDHash="))?;
    let hardened = text
        .lines()
        .filter(|line| line.starts_with("CodeDirectory "))
        .any(|line| {
            line.split_once("flags=")
                .and_then(|(_, rest)| rest.split_once('('))
                .and_then(|(_, rest)| rest.split_once(')'))
                .is_some_and(|(flags, _)| flags.split(',').any(|flag| flag == "runtime"))
        });
    if !shown || !hardened || hash.len() != 40 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return None;
    }
    let team = TeamId::parse("7GDLG48PV6")?;
    Some(format!(
        r#"{} and cdhash H"{hash}" and !entitlement["com.apple.security.get-task-allow"] and !entitlement["com.apple.security.cs.disable-library-validation"] and !entitlement["com.apple.security.cs.allow-dyld-environment-variables"]"#,
        link_requirement(identifier, &team)
    ))
}

#[cfg_attr(
    all(not(target_os = "macos"), not(test)),
    expect(dead_code, reason = "read only on macOS and by its tests")
)]
fn named_identifier<'a>(shown: &'a str, name: &str) -> Option<&'a str> {
    let identifier = shown
        .lines()
        .find_map(|line| line.strip_prefix("Identifier="))?
        .trim();
    let suffix_ok = |rest: &str| {
        rest.strip_prefix('-')
            .is_some_and(|hex| !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    let named = identifier
        .strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || suffix_ok(rest));
    named.then_some(identifier)
}

#[cfg_attr(
    all(not(target_os = "macos"), not(test)),
    expect(dead_code, reason = "read only on macOS and by its tests")
)]
fn link_requirement(identifier: &str, team: &TeamId) -> String {
    format!("identifier \"{identifier}\" and {}", team.requirement())
}

#[cfg(test)]
mod tests;
