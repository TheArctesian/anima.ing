//! The account profiles of the programs of this computer (R-784, AU-16), as Gas Town has them: a
//! handle, a description and a configuration folder for each, and one default for each program.
//! A thread is bound to its profile only by the variable of the folder in the environment of its
//! program (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`). The runner never reads, moves, links or deletes a
//! folder of a profile; it only makes one that is not there. The person signs in once in it.
//!
//! Pure, but for [`made`], which makes the folder.

use std::path::Path;

use agent_threads::control::{BadProfile, MAX_PROFILES, ProfileRow, Refusal, USUAL};
use agent_threads::drive::Program;

/// The programs that have account profiles.
pub const PROGRAMS: [Program; 2] = [Program::ClaudeCode, Program::Codex];

/// The named profiles, in the order the person added them. The usual folder of each program is
/// not kept: it is the profile [`USUAL`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profiles {
    named: Vec<ProfileRow>,
}

impl Profiles {
    /// The profiles of a record. A profile that breaks a rule, repeats a handle or a folder of
    /// its program, or passes the most, is left out, and so is a second default of a program:
    /// a record changed by hand never names a folder that a call could not name. Gives the
    /// number left out.
    #[must_use]
    pub fn of_record(saved: Vec<ProfileRow>) -> (Self, usize) {
        let mut kept = Self::default();
        let mut left_out = 0;
        let mut defaults = Vec::new();
        for row in saved {
            if row.default {
                defaults.push((row.program, row.handle.clone()));
            }
            match kept.added(row) {
                Ok(next) => kept = next,
                Err(_) => left_out += 1,
            }
        }
        for (program, handle) in defaults {
            if kept.of(program).any(|row| row.default) {
                continue;
            }
            if let Ok(next) = kept.defaulted(program, &handle) {
                kept = next;
            }
        }
        (kept, left_out)
    }

    /// The named profiles, as the record keeps them.
    #[must_use]
    pub fn named(&self) -> &[ProfileRow] {
        &self.named
    }

    /// The profiles of each program for a call: its usual folder first, then its named ones.
    #[must_use]
    pub fn rows(&self) -> Vec<ProfileRow> {
        PROGRAMS
            .into_iter()
            .flat_map(|program| {
                let usual = ProfileRow {
                    program,
                    handle: USUAL.to_owned(),
                    description: None,
                    folder: None,
                    default: !self.of(program).any(|row| row.default),
                };
                std::iter::once(usual).chain(self.of(program).cloned())
            })
            .collect()
    }

    fn of(&self, program: Program) -> impl Iterator<Item = &ProfileRow> {
        self.named.iter().filter(move |row| row.program == program)
    }

    /// The profiles with `row` added, not as the default.
    ///
    /// # Errors
    /// [`BadProfile`] when `row` breaks a rule, its program has a profile with its handle or its
    /// folder, or the computer has [`MAX_PROFILES`].
    pub fn added(&self, row: ProfileRow) -> Result<Self, BadProfile> {
        row.check()?;
        if self
            .of(row.program)
            .any(|kept| kept.handle == row.handle || kept.folder == row.folder)
        {
            return Err(BadProfile::Taken);
        }
        if self.named.len() >= MAX_PROFILES {
            return Err(BadProfile::Full);
        }
        let mut next = self.clone();
        next.named.push(ProfileRow {
            default: false,
            ..row
        });
        Ok(next)
    }

    /// The profiles with `handle` as the default of `program`; [`USUAL`] makes the usual folder
    /// the default again.
    ///
    /// # Errors
    /// [`Refusal::UnknownProfile`] when `program` has no profile `handle`.
    pub fn defaulted(&self, program: Program, handle: &str) -> Result<Self, Refusal> {
        if handle != USUAL && !self.of(program).any(|row| row.handle == handle) {
            return Err(Refusal::UnknownProfile);
        }
        let mut next = self.clone();
        for row in next.named.iter_mut().filter(|row| row.program == program) {
            row.default = row.handle == handle;
        }
        Ok(next)
    }

    /// The profile that a start of `program` that names `handle` uses: `None` is the usual
    /// folder. No handle is the default of the program.
    ///
    /// # Errors
    /// [`Refusal::UnknownProfile`] when `program` has no profile `handle`: a start never falls
    /// back on a different account.
    pub fn chosen(
        &self,
        program: Program,
        handle: Option<&str>,
    ) -> Result<Option<&ProfileRow>, Refusal> {
        match handle {
            None => Ok(self.of(program).find(|row| row.default)),
            Some(USUAL) => Ok(None),
            Some(handle) => self
                .of(program)
                .find(|row| row.handle == handle)
                .map(Some)
                .ok_or(Refusal::UnknownProfile),
        }
    }
}

/// `env` with the folder of `profile` in the variable of its program, in place of a value the
/// login gave it. The usual folder leaves `env` as the login has it.
#[must_use]
pub fn bound(
    mut env: Vec<(String, String)>,
    profile: Option<&ProfileRow>,
) -> Vec<(String, String)> {
    let Some((name, folder)) = profile.and_then(ProfileRow::variable) else {
        return env;
    };
    env.retain(|(named, _)| named != name);
    env.push((name.to_owned(), folder.to_string_lossy().into_owned()));
    env
}

/// Makes the folder of a new profile, mode 0700, when it is not there; a folder that is there is
/// left as it is.
///
/// # Errors
/// The I/O error, or [`std::io::ErrorKind::NotADirectory`] when the path is not a folder.
pub fn made(folder: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt as _;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    if std::fs::metadata(folder)?.is_dir() {
        Ok(())
    } else {
        Err(std::io::ErrorKind::NotADirectory.into())
    }
}

#[cfg(test)]
mod tests;
