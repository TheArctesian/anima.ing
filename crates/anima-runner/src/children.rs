//! The children that the supervisor starts as a different user (K12 Sections 6 and 7): the
//! helpers of this program as a run user or the install user, and the script of an install. Each
//! child gets an empty environment but `PATH` and no input but a pipe, and its output is never
//! logged. In the tests the children stay the user of the test (`switch` off).

use std::{path::PathBuf, process::Stdio};

use tokio::process::Command;

use crate::privilege::Identity;

/// The `PATH` of each child.
pub const PATH: &str = "/usr/local/bin:/usr/bin:/bin";

#[derive(Clone, Debug)]
pub struct Children {
    /// This program, for its helpers.
    pub program: PathBuf,
    /// Change to the user of the child: always on in the runner.
    pub switch: bool,
}

impl Children {
    /// `program` with `arguments` as `user`.
    #[must_use]
    pub fn command(&self, program: &std::path::Path, user: Identity) -> Command {
        let mut command = Command::new(program);
        command
            .env_clear()
            .env("PATH", PATH)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        if self.switch {
            command.uid(user.0).gid(user.0);
        }
        command
    }

    /// A helper of this program as `user`.
    #[must_use]
    pub fn helper(&self, user: Identity, helper: &str) -> Command {
        let mut command = self.command(&self.program, user);
        command.arg(helper);
        command
    }
}
