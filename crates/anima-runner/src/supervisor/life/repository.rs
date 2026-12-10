//! Step 5 of K12 Section 7.1: the clone of the repository of a run and its branch, as the run
//! user, with the token through the credential helper only.

use super::{Ending, Life, Prepared, failed};

impl Life {
    /// Step 5: the clone and the branch, with the token through the credential helper only.
    pub(super) async fn clone_repository(&self, prepared: &Prepared) -> Result<(), Ending> {
        let Some(workspace) = &prepared.repository else {
            return Ok(());
        };
        let helper = format!("!{} credential", self.children.program.display());
        let git = |arguments: &[&str]| {
            let mut command = self
                .children
                .command(std::path::Path::new("git"), prepared.user);
            command
                .env("HOME", &prepared.home)
                .env("GIT_TERMINAL_PROMPT", "0")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .args([
                    "-c",
                    "credential.helper=",
                    "-c",
                    &format!("credential.helper={helper}"),
                    "-c",
                    "core.hooksPath=/dev/null",
                ])
                .args(arguments)
                .current_dir(&prepared.workspace);
            command
        };
        let clone = [
            "clone",
            "--quiet",
            "--single-branch",
            "--branch",
            &workspace.base,
            "--",
            &workspace.repository,
            ".",
        ];
        let switch = ["switch", "--quiet", "--create", &workspace.branch];
        for arguments in [&clone[..], &switch[..]] {
            let status = git(arguments)
                .status()
                .await
                .map_err(|_| failed("step_failed"))?;
            if !status.success() {
                return Err(failed("step_failed"));
            }
        }
        Ok(())
    }
}
