//! `anima-local-hub busy`: what a restart of the hub of this computer would stop, for the desktop
//! app's restart into an update (UPD-003, R-896). The app asks here, not the hub that its window is
//! signed in to, so the answer is of this computer's hub. Counts only (LOG-007).

use std::io;
use std::process::{Command, Stdio};

use anima_database::Role;
use serde::{Deserialize, Serialize};

use crate::Folders;
use crate::account::{self, AccountError};
use crate::members::{Carried, HUB};
use crate::run;

/// The longest line that `anima-hub busy` prints is far below this; more is refused unread.
const PRINTED_LIMIT: usize = 256;

/// The live sessions of each operator and the builds that run, in the hub of this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Busy {
    pub live_sessions: u32,
    pub builds: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum BusyError {
    #[error(transparent)]
    Account(#[from] AccountError),
    #[error("anima-hub cannot be run ({0})")]
    Start(io::ErrorKind),
    /// The hub's own text is dropped: it can name the database (LOG-007).
    #[error("the hub did not count what it runs")]
    Refused,
    #[error("the hub printed no count that this program reads")]
    Unreadable,
}

/// `None` when the hub of this folder does not run: a restart stops nothing of it.
///
/// # Errors
/// [`AccountError::NotReady`] while the hub starts, [`AccountError::Untrusted`] as for `account`,
/// [`BusyError::Start`], [`BusyError::Refused`] or [`BusyError::Unreadable`].
pub fn read(folders: &Folders) -> Result<Option<Busy>, BusyError> {
    if !run::is_running(folders) {
        return Ok(None);
    }
    if !account::hub_is_ready(folders) {
        return Err(AccountError::NotReady.into());
    }
    let program = Carried::installed_in(&folders.programs()).program(HUB);
    account::trusted(folders, &program)?;
    let mut command = Command::new(&program);
    command.env_clear();
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", root);
    }
    let ended = command
        .arg("busy")
        .env(
            "ANIMA_DATABASE_URL_FILE",
            folders.database().url_file(Role::Hub),
        )
        .env("ANIMA_KEY_FILE", folders.vault_key())
        .current_dir(folders.root())
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|error| BusyError::Start(error.kind()))?;
    if !ended.status.success() {
        return Err(BusyError::Refused);
    }
    parse(&ended.stdout).map(Some)
}

/// Reads the one line of `anima-hub busy`; nothing else is taken for a count.
///
/// # Errors
/// [`BusyError::Unreadable`] for any other text.
pub fn parse(printed: &[u8]) -> Result<Busy, BusyError> {
    if printed.len() > PRINTED_LIMIT {
        return Err(BusyError::Unreadable);
    }
    // Only an object: serde would also take a list for the counts.
    match serde_json::from_slice(printed).map_err(|_| BusyError::Unreadable)? {
        object @ serde_json::Value::Object(_) => {
            serde_json::from_value(object).map_err(|_| BusyError::Unreadable)
        }
        _ => Err(BusyError::Unreadable),
    }
}

#[cfg(test)]
mod tests {
    use super::{Busy, parse};

    #[test]
    fn upd_003_the_counts_of_the_hub_are_read_from_its_one_line() {
        let read = parse(b"{\"liveSessions\":2,\"builds\":1}\n").unwrap();
        assert_eq!(
            read,
            Busy {
                live_sessions: 2,
                builds: 1
            }
        );
    }

    #[test]
    fn upd_003_any_other_text_is_no_count() {
        for printed in [
            &b""[..],
            b"null",
            b"{\"liveSessions\":2}",
            b"{\"liveSessions\":-1,\"builds\":0}",
            b"{\"liveSessions\":1,\"builds\":0,\"name\":\"x\"}",
            b"{\"liveSessions\":\"2\",\"builds\":0}",
            b"{\"liveSessions\":99999999999,\"builds\":0}",
            b"[2,1]",
        ] {
            assert!(
                parse(printed).is_err(),
                "{}",
                String::from_utf8_lossy(printed)
            );
        }
        let long = format!("{{\"liveSessions\":1,\"builds\":0}}{}", " ".repeat(300));
        assert!(parse(long.as_bytes()).is_err());
    }

    #[test]
    fn upd_003_parse_never_panics_on_any_bytes() {
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        for _ in 0..2000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let length = usize::try_from(seed % 300).unwrap();
            let bytes: Vec<u8> = (0..length)
                .map(|at| (seed.rotate_left(u32::try_from(at % 64).unwrap()) & 0xff) as u8)
                .collect();
            let _ = parse(&bytes);
        }
    }
}
