//! The switch at the machine for the copy of a sign-in (OD-THR145, K8 Section 14.1): the private
//! file `sign-in-copy.json` in the daemon folder, `{ "programs": ["claude_code", "codex"] }`.
//! Only the person at this computer sets it, with `anima-daemon sign-ins allow` or `deny`; the
//! hub cannot write the folder. Absent, empty, too large or unreadable means "no program".

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::Program;
use crate::config::home::Home;
use crate::config::private_file::{self, PrivateFileError};
use crate::work_switch::SwitchError;

pub const FILE: &str = "sign-in-copy.json";

/// The largest file that reads (K8 Section 14.1).
const LIMIT: usize = 4096;

#[derive(Default, Serialize, Deserialize)]
struct Switch {
    #[serde(default)]
    programs: Vec<String>,
}

/// The programs that `bytes` permits: each name that the daemon knows; nothing for a file that is
/// not the JSON of K8 Section 14.1.
#[must_use]
pub fn permitted_in(bytes: &[u8]) -> BTreeSet<Program> {
    if bytes.len() > LIMIT {
        return BTreeSet::new();
    }
    serde_json::from_slice::<Switch>(bytes).map_or_else(
        |_| BTreeSet::new(),
        |switch| {
            switch
                .programs
                .iter()
                .filter_map(|word| Program::parse(word))
                .collect()
        },
    )
}

/// The programs that the switch in `dir` permits now; none when the file is absent or is not the
/// private file of this user.
#[must_use]
pub fn permitted(dir: &Path) -> BTreeSet<Program> {
    match private_file::read_within(&dir.join(FILE), LIMIT) {
        Ok(Some(bytes)) => permitted_in(&bytes),
        Ok(None) | Err(_) => BTreeSet::new(),
    }
}

/// Permits `program` or stops permitting it, and keeps the other programs as they are. The file
/// is written to a temporary file in the same folder, then renamed.
///
/// # Errors
/// [`PrivateFileError`] when the file cannot be written; the old file then stays.
pub fn set(
    dir: &Path,
    program: Program,
    allow: bool,
) -> Result<BTreeSet<Program>, PrivateFileError> {
    let mut programs = permitted(dir);
    if allow {
        programs.insert(program);
    } else {
        programs.remove(&program);
    }
    let switch = Switch {
        programs: programs
            .iter()
            .map(|program| program.word().to_owned())
            .collect(),
    };
    let text = serde_json::to_vec(&switch).map_err(|error| PrivateFileError::Io(error.into()))?;
    private_file::write(dir, FILE, &text)?;
    Ok(programs)
}

/// `anima-daemon sign-ins allow <program>` or `deny <program>`: sets the switch and says what it
/// means. The running daemon reads it again at each request of the hub, so a `deny` applies at
/// once.
///
/// # Errors
/// [`SwitchError`] when the daemon folder or the file cannot be written.
pub fn turn_and_say(home: &Home, program: Program, allow: bool) -> Result<(), SwitchError> {
    home.ensure()?;
    set(home.dir(), program, allow)?;
    if allow {
        eprintln!(
            "The hub may copy the sign-in of {} from this computer when you ask for it in Anima.",
            program.word()
        );
    } else {
        eprintln!(
            "The hub cannot copy the sign-in of {} from this computer. A copy that the hub already holds stays until you remove it in Anima.",
            program.word()
        );
    }
    Ok(())
}
