//! Single-launch provider state. No credentials are put in runner events,
//! command arguments, environment variables, or the normal provider home.
use super::{
    super::{Runner, socket},
    polling::enrolled,
};
use crate::{
    config::{home::Home, private_file},
    hub::answer::Answer,
    remote_code::wire::ClaimedLaunch,
};
use agent_threads::{control::RunState, drive::Program};
use std::{path::Path, time::Duration};
use tokio::{task::JoinHandle, time::Instant};
use uuid::Uuid;

pub(in crate::threads::runner) struct Profile {
    folder: tempfile::TempDir,
    program: Program,
    monitor: JoinHandle<()>,
    prepared: Instant,
    runner: Option<Uuid>,
}
impl Drop for Profile {
    fn drop(&mut self) {
        self.monitor.abort();
    }
}

fn stage(base: &Path, program: Program, bytes: &[u8]) -> Option<tempfile::TempDir> {
    use std::os::unix::fs::PermissionsExt as _;
    if !private_file::folder_private(base).ok()? {
        return None;
    }
    let folder = tempfile::Builder::new()
        .prefix(".launch-profile-")
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir_in(base)
        .ok()?;
    private_file::write(folder.path(), ".anima-lease", b"1").ok()?;
    let file = match program {
        Program::Codex => {
            private_file::write(
                folder.path(),
                "config.toml",
                b"cli_auth_credentials_store = \"file\"\n",
            )
            .ok()?;
            "auth.json"
        }
        Program::ClaudeCode if cfg!(target_os = "linux") => ".credentials.json",
        _ => return None,
    };
    private_file::write(folder.path(), file, bytes).ok()?;
    Some(folder)
}

impl Profile {
    pub(super) async fn obtain(home: Home, claim: &ClaimedLaunch, stamp: [u8; 32]) -> Option<Self> {
        let p = &claim.parameters;
        if !claim.valid() || p.shared_source.is_none() {
            return None;
        }
        let delivery = enrolled(home.clone()).await?;
        if delivery.credential_stamp() != stamp {
            return None;
        }
        let launch = p.launch;
        let Answer::Accepted(Some(bytes)) = delivery.provider_profile(launch, false).await else {
            return None;
        };
        let folder = stage(home.dir(), p.program, bytes.expose())?;
        let monitor = tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(20)).await;
                let Some(active) = enrolled(home.clone()).await else {
                    return;
                };
                if active.credential_stamp() != stamp
                    || !matches!(
                        active.provider_profile(launch, true).await,
                        Answer::Accepted(None)
                    )
                {
                    return;
                }
            }
        });
        Some(Self {
            folder,
            program: p.program,
            monitor,
            prepared: Instant::now(),
            runner: None,
        })
    }

    pub(super) fn bind(
        &mut self,
        runner: Uuid,
        program: Program,
        env: &mut Vec<(String, String)>,
    ) -> Option<()> {
        if program != self.program || self.runner.is_some() || self.monitor.is_finished() {
            return None;
        }
        let key = match program {
            Program::Codex => "CODEX_HOME",
            Program::ClaudeCode => "CLAUDE_CONFIG_DIR",
            Program::Grok | Program::Copilot | Program::Opencode => return None,
        };
        env.retain(|(name, _)| {
            name != key
                && !name.starts_with("ANTHROPIC_")
                && !name.starts_with("OPENAI_")
                && !name.starts_with("CLAUDE_CODE_OAUTH_")
        });
        env.push((key.into(), self.folder.path().to_str()?.into()));
        self.runner = Some(runner);
        Some(())
    }
}

impl Runner {
    // The single runner owns this private directory. On a crash the
    // in-memory monitor is gone and the old launch cannot be resumed.
    pub(in crate::threads::runner) fn clean_abandoned_profiles(&self) {
        let home = self.remote_home();
        if !private_file::folder_private(home.dir()).unwrap_or(false) {
            return;
        }
        let Ok(entries) = home.dir().read_dir() else {
            return;
        };
        for entry in entries.flatten() {
            if !entry
                .file_name()
                .to_string_lossy()
                .starts_with(".launch-profile-")
            {
                continue;
            }
            let path = entry.path();
            if entry.file_type().is_ok_and(|kind| kind.is_dir())
                && private_file::folder_private(&path).unwrap_or(false)
                && private_file::read(&path.join(".anima-lease"))
                    .ok()
                    .flatten()
                    .is_some_and(|data| data.as_slice() == b"1")
            {
                let _ = std::fs::remove_dir_all(path);
            }
        }
    }

    pub(super) async fn reap_profiles(&mut self) {
        let mut expired = Vec::new();
        for (id, thread) in &self.threads {
            if let Some(launch) = thread.delegated
                && thread.row.state != RunState::Stopped
                && !self.remote.profiles.get(&launch).is_some_and(|profile| {
                    profile.runner == Some(*id) && !profile.monitor.is_finished()
                })
            {
                expired.push(*id);
            }
        }
        self.remote.profiles.retain(|_, profile| {
            let Some(id) = profile.runner else {
                return !profile.monitor.is_finished()
                    && profile.prepared.elapsed() < Duration::from_secs(60);
            };
            if self
                .threads
                .get(&id)
                .is_none_or(|thread| thread.row.state == RunState::Stopped)
            {
                return false;
            }
            !profile.monitor.is_finished()
        });
        for id in expired {
            let (back, _rx) = socket::internal_caller();
            let _ = self.stop(id, back).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_is_private_and_temporary() {
        use std::os::unix::fs::PermissionsExt as _;
        let base = tempfile::tempdir().unwrap();
        std::fs::set_permissions(base.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let profile = stage(base.path(), Program::Codex, b"{}").unwrap();
        let path = profile.path().join("auth.json");
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
        assert!(!base.path().join("auth.json").exists());
        drop(profile);
        assert!(!path.exists());
    }
}
