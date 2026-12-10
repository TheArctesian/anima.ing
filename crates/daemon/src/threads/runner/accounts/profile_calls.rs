//! The account profiles in the runner (R-784): the calls of the person that add one or choose
//! the default of a program, each in the record before it is answered; the profiles of the
//! record at a start; and the report of the account of a thread under its profile.

use agent_threads::control::{Action, Outcome, ProfileRow, Refusal};
use agent_threads::drive::{AccountFacts, Program};
use uuid::Uuid;

use super::super::Runner;
use super::profiles::{self, Profiles};

impl Profiles {
    /// The profiles of the record at the start of the runner. A profile that breaks a rule is
    /// left out, and only their number goes to the log: no handle and no folder.
    pub fn kept(saved: Vec<ProfileRow>) -> Self {
        let (profiles, left_out) = Self::of_record(saved);
        if left_out > 0 {
            tracing::warn!(
                left_out,
                "the record named account profiles that break a rule"
            );
        }
        profiles
    }
}

impl Runner {
    /// The account that the program of `thread` reported, kept under the profile of the thread.
    pub(in super::super) fn account_reported(
        &mut self,
        thread: Uuid,
        program: Program,
        facts: AccountFacts,
    ) {
        let profile = self
            .threads
            .get(&thread)
            .and_then(|thread| thread.row.profile.clone());
        let now = chrono::Utc::now();
        self.said
            .accounts
            .note((program, profile.as_deref()), facts, now);
    }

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
