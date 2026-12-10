//! The calls of the person that change the account profiles (R-784): add one, or choose the
//! default of a program. Each change is in the record before it is answered.

use agent_threads::control::{Action, Outcome, ProfileRow, Refusal};

use super::super::Runner;
use super::profiles::{self, Profiles};

impl Runner {
    /// `AddProfile` or `DefaultProfile`: the profiles after the change, or why it was refused.
    pub(in super::super) fn profile_call(&mut self, action: Action) -> Outcome {
        let changed = match action {
            Action::AddProfile {
                program,
                handle,
                description,
                folder,
            } => self.with_profile(ProfileRow {
                program,
                handle,
                description: description.filter(|words| !words.trim().is_empty()),
                folder: Some(folder),
                default: false,
            }),
            Action::DefaultProfile { program, handle } => self.profiles.defaulted(program, &handle),
            _ => Err(Refusal::BadValue),
        };
        match changed.and_then(|next| self.keep_profiles(next)) {
            Ok(()) => Outcome::Profiles {
                profiles: self.profiles.rows(),
            },
            Err(why) => Outcome::Refused { why },
        }
    }

    /// The profiles with `row`, after its folder is there: the folder is made when it is not,
    /// and never moved, linked or deleted.
    fn with_profile(&self, row: ProfileRow) -> Result<Profiles, Refusal> {
        let next = self
            .profiles
            .added(row)
            .map_err(|bad| said(&bad.to_string()))?;
        let folder = next
            .named()
            .last()
            .and_then(|row| row.folder.as_deref())
            .ok_or(Refusal::BadValue)?;
        profiles::made(folder).map_err(|error| {
            // The kind only: the path is of the person, and the error text may name it.
            tracing::info!(kind = ?error.kind(), "the folder of a new account profile was not made");
            said("The folder of the profile could not be made, or it is not a folder.")
        })?;
        Ok(next)
    }

    /// Keeps `next` when the record takes it; else the profiles stay as they were.
    fn keep_profiles(&mut self, next: Profiles) -> Result<(), Refusal> {
        let before = std::mem::replace(&mut self.profiles, next);
        if self.written() {
            return Ok(());
        }
        self.profiles = before;
        Err(said("The profiles could not be saved."))
    }
}

fn said(words: &str) -> Refusal {
    Refusal::Profile {
        said: words.to_owned(),
    }
}
