//! Step 7 of a run (K12 Section 7.6): the end of each process of the run user, the clean-up as
//! that user, and the checks by user and by name.

use anima_runner_channel::message::{Cleaned, from_runner::Cleanup};

use super::{Life, saved::Lease};
use crate::{
    place::{self, Names},
    privilege::Identity,
    processes,
};

impl Life {
    /// Step 7 of K12 Section 7.6: the end of each process, the clean-up as the run user, and the
    /// checks by user and by name.
    pub(super) async fn clean(
        &self,
        user: Identity,
        names: Option<&Names>,
        lease: Option<Lease>,
    ) -> (Cleanup, bool, bool) {
        let proc = self.proc.clone();
        let ended =
            tokio::task::spawn_blocking(move || processes::end_all(&proc, user.0, 50)).await;
        let no_process = matches!(ended, Ok(Ok(true)));
        let Some(names) = names else {
            let cleanup = Cleanup {
                home: Cleaned::Deleted,
                workspace: Cleaned::Deleted,
                sign_in: Cleaned::Deleted,
            };
            return (cleanup, no_process, lease.is_none());
        };
        let saved = match lease {
            Some(lease) => {
                no_process
                    && lease
                        .save(
                            &self.children,
                            user,
                            &self.work_folder.join(&names.workspace),
                        )
                        .await
                        .is_ok()
            }
            None => true,
        };
        let mut command = self.children.helper(user, "clean");
        command
            .arg(&self.runs_folder)
            .arg(&self.work_folder)
            .arg(&names.home)
            .arg(&names.workspace);
        drop(command.status().await);
        let home = place::absent(&self.runs_folder, &names.home);
        let workspace = place::absent(&self.work_folder, &names.workspace);
        let word = |deleted: bool| {
            if deleted {
                Cleaned::Deleted
            } else {
                Cleaned::Failed
            }
        };
        let cleanup = Cleanup {
            home: word(home),
            workspace: word(workspace),
            sign_in: word(home),
        };
        (cleanup, no_process && home && workspace, saved)
    }
}
