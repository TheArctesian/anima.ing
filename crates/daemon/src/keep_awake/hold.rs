//! A hold is a child program that follows the process of the daemon, so it ends when the daemon
//! ends, also after a failure.

use std::{path::PathBuf, process::Stdio, time::Duration};

use daemon_core::wire::KeepAwakeState;
use rustix::process::{Pid, Signal, kill_process_group};
use tokio::{
    io::AsyncReadExt as _,
    process::{Child, Command},
    time::timeout,
};

use crate::readers::command::PATH;

/// `caffeinate` that ends this soon after its start was refused.
const SETTLE: Duration = Duration::from_millis(400);

/// The longest that logind has to answer.
const ANSWER: Duration = Duration::from_secs(5);

/// `$0` is the followed process. `systemd-inhibit` runs it only after logind gave the hold, so its
/// word is the proof.
const HELD: &str = r#"echo held; exec tail --pid="$0" -f /dev/null"#;

pub(super) enum Programs {
    Mac { caffeinate: PathBuf },
    Linux { inhibit: PathBuf },
}

impl Programs {
    pub(super) fn of_this_system() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac {
                caffeinate: "/usr/bin/caffeinate".into(),
            }
        } else {
            Self::Linux {
                inhibit: "systemd-inhibit".into(),
            }
        }
    }

    /// A hold of this computer until the process `followed` ends; `None` when the system refused
    /// it.
    pub(super) async fn hold(&self, followed: u32) -> Option<Hold> {
        let followed = followed.to_string();
        match self {
            Self::Mac { caffeinate } => {
                let mut command = Command::new(caffeinate);
                command.args(["-i", "-w", &followed]);
                let mut hold = Hold::start(command, KeepAwakeState::Held)?;
                timeout(SETTLE, hold.0.wait())
                    .await
                    .is_err()
                    .then_some(hold)
            }
            Self::Linux { inhibit } => {
                // A daemon with no session of a person, such as the system unit, may hold only
                // `idle`; `sleep` also stops the sleep that a desktop session asks for.
                for (what, state) in [
                    ("sleep:idle", KeepAwakeState::Held),
                    ("idle", KeepAwakeState::HeldIdle),
                ] {
                    let mut command = Command::new(inhibit);
                    command
                        .arg(format!("--what={what}"))
                        .args(["--who=Anima", "--why=Keep awake", "--mode=block"])
                        .args(["sh", "-c", HELD, &followed]);
                    let Some(mut hold) = Hold::start(command, state) else {
                        continue;
                    };
                    if hold.proved().await {
                        return Some(hold);
                    }
                }
                None
            }
        }
    }
}

/// Dropping it ends its process group.
pub(super) struct Hold(Child, KeepAwakeState);

impl Hold {
    fn start(mut command: Command, state: KeepAwakeState) -> Option<Self> {
        let child = command
            .env_clear()
            .env("PATH", PATH)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .kill_on_drop(true)
            .spawn()
            .ok()?;
        Some(Self(child, state))
    }

    async fn proved(&mut self) -> bool {
        let Some(mut said) = self.0.stdout.take() else {
            return false;
        };
        let mut word = [0; 4];
        matches!(timeout(ANSWER, said.read_exact(&mut word)).await, Ok(Ok(_)))
    }

    pub(super) fn alive(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(None))
    }

    pub(super) const fn state(&self) -> KeepAwakeState {
        self.1
    }

    #[cfg(test)]
    pub(super) fn process(&self) -> Option<u32> {
        self.0.id()
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        // No process ID: the program ended and was reaped, so its group is gone.
        let group = self.0.id().and_then(|id| i32::try_from(id).ok());
        if let Some(group) = group.and_then(Pid::from_raw) {
            // It fails only when the group ended meanwhile.
            let _ = kill_process_group(group, Signal::TERM);
        }
    }
}
