//! A person-requested read of one accepted destination and branch.

use std::time::Duration;

use agent_threads::git::{GitOutcome, GitRefusal, RemoteCheck};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::{OwnedMutexGuard, Semaphore};

use super::place::{self, Home, Worktree, own};
use super::run::folder::FolderId;
use super::run::settings::{self, Setting};
use super::run::{Git, GitError, Run, hooks, said};
use super::{Caller, Engine, project, push, status, trust};

const TIMEOUT: Duration = Duration::from_secs(20);
const CACHE: &str = "remote-branch-check.json";
const REMOTE: &str = "anima-ask-remote";
const SSH: &str = "/usr/bin/ssh -F /dev/null -o BatchMode=yes -o ProxyCommand=none -o ProxyJump=none -o PermitLocalCommand=no -o ClearAllForwardings=yes";
static ASKS: Semaphore = Semaphore::const_new(2);

struct Destination {
    remote: String,
    url: String,
    branch: String,
    local: String,
}

#[derive(Deserialize, Serialize)]
struct Observation {
    address: String,
    identity: Option<FolderId>,
    branch: String,
    commit: Option<String>,
    tried_at: i64,
    failures: u8,
    #[serde(default)]
    from_anima: bool,
}

impl Engine {
    pub(super) async fn ask_remote(
        &self,
        caller: Caller,
        worktree: &Worktree,
        index: OwnedMutexGuard<()>,
    ) -> Result<GitOutcome, GitRefusal> {
        let git = self.git.for_worktree(worktree).await?;
        let listed = project::settings(&git, &worktree.layout(), worktree.folder()).await?;
        let hooks = hooks::of(caller.access, self.as_thread.as_ref(), (worktree, &listed));
        trust::accepted(worktree, &listed, hooks.as_ref())?;
        let target = Destination::of(&git, worktree, &listed).await?;
        if target.url.starts_with("http://") {
            return Err(GitRefusal::Failed {
                said: "Checking a remote requires HTTPS or SSH.".into(),
            });
        }
        push::destination(&target.url, git.local_remotes())?;
        let previous = latest(&self.home, worktree);
        let old = previous
            .as_ref()
            .filter(|found| found.matches(worktree, (&target.url, &target.branch)));
        let now = Utc::now().timestamp();
        if let Some(previous) = previous.as_ref().filter(|previous| !previous.from_anima) {
            let delay = 60i64 << previous.failures.min(4);
            if now >= previous.tried_at && now - previous.tried_at < delay.min(900) {
                let old = old.ok_or(GitRefusal::RemoteCheckBusy)?;
                return Ok(GitOutcome::RemoteChecked(
                    target.report(&git, worktree, old).await,
                ));
            }
        }
        let _permit = ASKS
            .try_acquire()
            .map_err(|_| GitRefusal::RemoteCheckBusy)?;
        drop(index);
        let answer = ask(&git, worktree, &target, &listed).await;
        let count = if answer.is_ok() {
            0
        } else {
            1 + old.map_or(0, |previous| previous.failures.min(5))
        };
        let observed = target.observation(worktree, answer.unwrap_or_default(), count);
        observed.keep(&self.home, worktree)?;
        Ok(GitOutcome::RemoteChecked(
            target.report(&git, worktree, &observed).await,
        ))
    }
}

impl Destination {
    async fn of(git: &Git, worktree: &Worktree, listed: &[Setting]) -> Result<Self, GitRefusal> {
        let tip = own::tip(git, worktree).await?;
        let branch = tip.branch.ok_or(GitRefusal::DetachedHead)?;
        place::branch_name(&branch)?;
        if !worktree.owns(&branch) {
            return Err(GitRefusal::NotOurBranch);
        }
        let local = tip.commit.ok_or(GitRefusal::NoCommits)?;
        let (remote, url) = status::remote(listed).ok_or(GitRefusal::NoRemote)?;
        Ok(Self {
            remote,
            url,
            branch,
            local,
        })
    }

    fn read(&self, home: &Home, worktree: &Worktree) -> Option<Observation> {
        read(home, worktree, (&self.url, &self.branch))
    }

    fn observation(
        &self,
        worktree: &Worktree,
        commit: Option<String>,
        failures: u8,
    ) -> Observation {
        Observation {
            address: address(&self.url),
            identity: worktree.record().folder_id,
            branch: self.branch.clone(),
            commit,
            tried_at: Utc::now().timestamp(),
            failures,
            from_anima: false,
        }
    }

    async fn report(&self, git: &Git, worktree: &Worktree, observed: &Observation) -> RemoteCheck {
        let failed = observed.failures > 0;
        let commit = if failed {
            status::sent(git, worktree, (&self.url, &self.branch)).await
        } else {
            observed.commit.clone()
        };
        RemoteCheck {
            remote: self.remote.clone(),
            url: said::destination(&self.url),
            branch: self.branch.clone(),
            local: self.local.clone(),
            from_anima: observed.from_anima || (failed && commit.is_some()),
            commit,
            asked_at: observed.tried_at,
            failed,
        }
    }
}

impl Observation {
    fn matches(&self, worktree: &Worktree, (url, branch): (&str, &str)) -> bool {
        self.branch == branch
            && self.address == address(url)
            && self.identity == worktree.record().folder_id
    }

    fn keep(&self, home: &Home, worktree: &Worktree) -> Result<(), GitRefusal> {
        let refused = |_| GitRefusal::Failed {
            said: "The destination was checked but the result could not be saved.".into(),
        };
        let bytes = serde_json::to_vec(self)
            .map_err(std::io::Error::other)
            .map_err(refused)?;
        home.write_state(&worktree.record().own.join(CACHE), &bytes)
            .map_err(refused)
    }
}

pub(super) async fn cached(
    home: &Home,
    git: &Git,
    worktree: &Worktree,
    listed: &[Setting],
) -> Option<RemoteCheck> {
    let target = Destination::of(git, worktree, listed).await.ok()?;
    let observed = target.read(home, worktree)?;
    Some(target.report(git, worktree, &observed).await)
}

pub(super) async fn pushed(
    home: &Home,
    git: &Git,
    worktree: &Worktree,
    destination: (&str, &str),
) -> Option<String> {
    if let Some(observed) =
        read(home, worktree, destination).filter(|observed| observed.failures == 0)
    {
        if !observed.from_anima && !(0..60).contains(&(Utc::now().timestamp() - observed.tried_at))
        {
            return None;
        }
        return observed.commit;
    }
    status::sent(git, worktree, destination).await
}

pub(super) fn note_push(
    home: &Home,
    worktree: &Worktree,
    (url, branch, commit): (&str, &str, &str),
) {
    let observed = Observation {
        address: address(url),
        identity: worktree.record().folder_id,
        branch: branch.to_owned(),
        commit: Some(commit.to_owned()),
        tried_at: Utc::now().timestamp(),
        failures: 0,
        from_anima: true,
    };
    if let Err(error) = observed.keep(home, worktree) {
        tracing::debug!(?error, "Could not retain remote branch status");
    }
}

fn read(home: &Home, worktree: &Worktree, (url, branch): (&str, &str)) -> Option<Observation> {
    latest(home, worktree).filter(|seen| seen.matches(worktree, (url, branch)))
}

fn latest(home: &Home, worktree: &Worktree) -> Option<Observation> {
    let bytes = home.read_state(&worktree.record().own.join(CACHE)).ok()??;
    let seen: Observation = serde_json::from_slice(&bytes).ok()?;
    (seen.identity == worktree.record().folder_id).then_some(seen)
}

fn address(url: &str) -> String {
    crate::model::fetch::hex(&Sha256::digest(url.as_bytes()))
}

async fn ask(
    git: &Git,
    worktree: &Worktree,
    target: &Destination,
    listed: &[Setting],
) -> Result<Option<String>, ()> {
    let reference = format!("refs/heads/{}", target.branch);
    let args = [
        "-c",
        "http.followRedirects=false",
        "-c",
        "protocol.git.allow=never",
        "ls-remote",
        "--exit-code",
        "--heads",
        "--",
        REMOTE,
        &reference,
    ];
    let mut run = Run::new(worktree.folder(), args)
        .for_the_person()
        .with_time(TIMEOUT)
        .with_env("GIT_CONFIG_NOSYSTEM", "1")
        .with_env("GIT_CONFIG_GLOBAL", "/dev/null")
        .with_env("GIT_SSH_COMMAND", SSH)
        .with_setting(&format!("remote.{REMOTE}.url"), &target.url);
    for (name, value) in settings::push_auth(listed) {
        if !matches!(name.rsplit('.').next(), Some("proxy" | "proxyauthmethod")) {
            run = run.with_setting(name, value);
        }
    }
    match git.text(run).await {
        Ok(row) => {
            let (oid, found) = row.split_once('\t').ok_or(())?;
            let valid =
                matches!(oid.len(), 40 | 64) && oid.bytes().all(|byte| byte.is_ascii_hexdigit());
            (found == reference && valid)
                .then(|| Some(oid.to_ascii_lowercase()))
                .ok_or(())
        }
        Err(GitError::Failed { code: Some(2), .. }) => Ok(None),
        Err(_) => Err(()),
    }
}
