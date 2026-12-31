//! The check of the end of a tree (WKS-058). It asks for no live process, because the thread of the launch can
//! have ended while the threads below it work.

use super::{Admission, Cause, Delivered, Journal, LaunchState, Store, StoreError};
use crate::config::Config;

impl Store {
    /// As [`Store::admit`], for `StopTree`. `folder` is what the policy of this computer says of the folder of
    /// the thread now.
    ///
    /// # Errors
    /// Storage failed or the delivered ID conflicts.
    pub(crate) fn admit_tree(
        &self,
        delivered: &Delivered,
        enrollment: &Config,
        folder: Result<(), Cause>,
    ) -> Result<Admission, StoreError> {
        self.admit_when(delivered, |journal| {
            owned(journal, delivered, enrollment).and(folder)
        })
    }
}

fn owned(journal: &Journal, delivered: &Delivered, enrollment: &Config) -> Result<(), Cause> {
    let launch = journal
        .launches
        .get(&delivered.launch)
        .filter(|saved| saved.owns(&delivered.owner, delivered.thread))
        .filter(|saved| saved.enrolled_at(enrollment.device, &enrollment.hub))
        .ok_or(Cause::ThreadUnknown)?;
    match &launch.state {
        LaunchState::Created {
            withdrawn: false, ..
        } => Ok(()),
        LaunchState::Created { .. } => Err(Cause::FolderNotPermitted),
        _ => Err(Cause::ThreadUnknown),
    }
}
