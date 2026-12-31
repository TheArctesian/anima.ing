//! Whether the program that shares folders agrees with the folder record.
use crate::{
    Result,
    folders::Facts,
    known::{self, Known},
    record::Folder,
};
use serde_json::Value;
use std::time::{Duration, Instant};

/// After a refusal it is asked again this often, also when nothing else happens.
const AGAIN: Duration = Duration::from_secs(15);
/// How long the question of a change may take. Samba has 5 seconds to end its connections, and a
/// router some seconds to answer.
const CHANGE: Duration = Duration::from_mins(1);
/// How long the next change waits at most for a question that nobody asked for.
const RETRY: Duration = Duration::from_secs(10);

pub struct Agreement<F> {
    /// Tells that program to read the record, and waits for so long until the shares are like it.
    follow: F,
    /// What it was told last.
    told: Vec<Known>,
    /// When it is asked again. `None` while it agrees.
    again: Option<Instant>,
    /// The folders as it agreed to them, and each later one as a list showed it first: from then on
    /// a person can share it.
    agreed: Vec<Folder>,
    pub pause: Duration,
}

impl<F: FnMut(Duration) -> Result<()>> Agreement<F> {
    /// At a start nobody knows an earlier state than the record, and the question is due at once.
    pub fn new(follow: F, facts: &Facts) -> Self {
        Self {
            follow,
            told: known::all(&facts.record, facts.root()),
            again: Some(Instant::now()),
            agreed: facts.record.folders.clone(),
            pause: AGAIN,
        }
    }

    pub const fn holds(&self) -> bool {
        self.again.is_none()
    }

    /// How long nothing needs to be asked. `None` is for ever.
    pub fn rest(&self) -> Option<Duration> {
        let again = self.again?;
        Some(again.saturating_duration_since(Instant::now()))
    }

    /// Ask again without a change.
    pub fn retry(&mut self, known: Vec<Known>) -> Result<()> {
        self.reach(known, RETRY)
    }

    /// Ask that program, whatever it said before. After a refusal nobody knows what is shared, so
    /// also the way back to an earlier name is told.
    fn reach(&mut self, known: Vec<Known>, limit: Duration) -> Result<()> {
        self.told = known;
        let agreed = (self.follow)(limit);
        self.again = agreed.is_err().then(|| Instant::now() + self.pause);
        agreed
    }

    /// A caller hears of a folder that is removed or has another name only when the network agrees.
    /// Also after an error the record can have changed. A change of something else is not held up by
    /// an earlier refusal, and a new folder is open to nobody yet.
    pub fn after(
        &mut self,
        known: Vec<Known>,
        renames: bool,
        answered: Result<Value>,
    ) -> Result<Value> {
        // A rename to the name that it has already changes nothing, and says that the name counts.
        let repeats = renames && answered.is_ok() && !self.holds();
        if known == self.told && !repeats {
            return answered;
        }
        let only_adds = known != self.told && self.told.iter().all(|old| known.contains(old));
        let told = self.reach(known, CHANGE);
        if only_adds {
            return answered;
        }
        answered.and_then(|answer| told.map(|()| answer))
    }

    /// What a list may show now: all of `facts`, but no folder with another name, in Removed, put
    /// back or gone before that program agreed.
    pub fn shown(&mut self, mut facts: Facts) -> Facts {
        let folders = &mut facts.record.folders;
        if self.holds() {
            self.agreed.clone_from(folders);
            return facts;
        }
        for folder in folders.iter() {
            if self.agreed.iter().all(|agreed| agreed.id != folder.id) {
                self.agreed.push(folder.clone());
            }
        }
        *folders = self
            .agreed
            .iter()
            .map(|old| not_yet(old, folders))
            .collect();
        facts
    }
}

/// The folder as it is now, with the name and the place that were agreed.
fn not_yet(agreed: &Folder, now: &[Folder]) -> Folder {
    let Some(now) = now.iter().find(|now| now.id == agreed.id) else {
        // It is erased, and its points with it.
        return Folder {
            points: Vec::new(),
            ..agreed.clone()
        };
    };
    let mut folder = now.clone();
    folder.name.clone_from(&agreed.name);
    if folder.removed.is_some() != agreed.removed.is_some() {
        folder.removed.clone_from(&agreed.removed);
    }
    folder
}
