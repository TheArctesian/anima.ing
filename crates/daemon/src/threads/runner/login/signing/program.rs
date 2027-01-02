//! The program of a vendor while it makes a sign-in.

use std::process::Stdio;
use std::time::Duration;

use rustix::process::Signal;
use tokio::process::{Child, ChildStdin, Command};

use super::super::group::Group;
use super::Start;

/// How long a program has to end by itself, so that it can finish its write of the login.
const ENDS: Duration = Duration::from_secs(3);

/// Runs the program and gives its status. Its input closes when the daemon ends, also when nothing
/// could be dropped: then each process of the group ends, and no server of a sign-in stays.
const WITH_THE_DAEMON: &str = r#"exec 3<&0 0</dev/null
(trap '' TERM; unset TMOUT; read -r _ <&3; kill -s KILL 0) &
watch=$!
trap : TERM
"$@" 3<&- &
program=$!
wait "$program"
status=$?
while kill -0 "$program" 2>/dev/null; do wait "$program"; status=$?; done
kill -s KILL "$watch" 2>/dev/null
exit "$status""#;

#[derive(Debug)]
pub struct Running {
    pub child: Child,
    group: Group,
    /// Open while the daemon lives.
    _lives: ChildStdin,
}

impl Running {
    /// Starts the program of `start` in `/`, which has no project files, with no input.
    pub fn spawn(start: &Start, args: &[&str], more: &[(&str, &str)]) -> Option<Self> {
        let mut child = Command::new("/bin/sh")
            .args(["-c", WITH_THE_DAEMON, "sh"])
            .arg(&start.path)
            .args(args)
            .current_dir("/")
            .env_clear()
            .envs(start.env.iter().map(|(name, value)| (name, value)))
            .envs(more.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .kill_on_drop(true)
            .spawn()
            .ok()?;
        let group = Group::of(&child);
        let lives = child.stdin.take()?;
        Some(Self {
            child,
            group,
            _lives: lives,
        })
    }

    pub async fn end(&mut self) {
        self.group.signal(Signal::TERM);
        let _ = tokio::time::timeout(ENDS, self.child.wait()).await;
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use agent_threads::control::SignInWith;
    use agent_threads::drive::Program;
    use rustix::process::{Pid, test_kill_process};

    use super::*;

    fn runs(folder: &std::path::Path, text: &str) -> Running {
        let path = folder.join("program");
        std::fs::write(&path, text).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let start = Start {
            program: Program::Copilot,
            with: SignInWith::GithubCopilot,
            path,
            env: Vec::new(),
            key: None,
            look_first: false,
        };
        let home = folder.to_string_lossy().into_owned();
        // A shell gives up on its input after this many seconds.
        let more = [("KEPT", home.as_str()), ("TMOUT", "1")];
        Running::spawn(&start, &["one word"], &more).unwrap()
    }

    #[tokio::test]
    async fn th263_the_program_ends_when_the_daemon_is_gone() {
        let folder = tempfile::tempdir().unwrap();
        let text = "#!/bin/sh\necho $$ > \"$KEPT/id\"\nexec /bin/sleep 1000\n";
        let Running {
            mut child,
            group,
            _lives: lives,
        } = runs(folder.path(), text);
        let id = loop {
            let text = std::fs::read_to_string(folder.path().join("id")).unwrap_or_default();
            if let Ok(id) = text.trim().parse() {
                break Pid::from_raw(id).unwrap();
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        };
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert!(child.try_wait().unwrap().is_none(), "it lives on");
        // What the end of the daemon does by itself: no value is dropped.
        drop(lives);
        child.wait().await.unwrap();
        while test_kill_process(id).is_ok() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        drop(group);
    }

    #[tokio::test]
    async fn th263_the_program_gives_its_status_and_has_time_for_its_last_write() {
        let folder = tempfile::tempdir().unwrap();
        let mut running = runs(
            folder.path(),
            "#!/bin/sh\n[ \"$1\" = 'one word' ] && exit 7\n",
        );
        assert_eq!(running.child.wait().await.unwrap().code(), Some(7));

        let text = "#!/bin/sh\ntrap '/bin/sleep 0.3; echo done > \"$KEPT/last\"; exit 0' TERM\necho > \"$KEPT/ready\"\nwhile :; do /bin/sleep 0.05; done\n";
        let mut running = runs(folder.path(), text);
        while !folder.path().join("ready").exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        running.end().await;
        assert!(folder.path().join("last").exists());
    }
}
