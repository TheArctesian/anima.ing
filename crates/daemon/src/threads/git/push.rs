//! A push that the person asked for (TH45): the branch of the worktree to its remote, never by
//! force, and the default branch only with a yes of its own.
//!
//! I/O: `git push` from the Git folder of the runner, with the credentials that git itself
//! finds; the runner reads none.

use agent_threads::git::{GitOutcome, GitRefusal, PrePush, Status};

pub mod pull_request;
pub(super) mod review;

use super::place::{self, Worktree, own};
use super::run::hooks::{self, Hooks};
use super::run::settings::{self, Setting};
use super::run::{Git, REMOTE_TIME, Run};
use super::{Caller, Engine, PushRequest, checkpoint, project, remote, status, trust};

impl Engine {
    /// A push: the checks with the index held, then the remote without it.
    pub(super) async fn push(
        &self,
        (caller, request): (Caller, PushRequest),
        worktree: &Worktree,
        index: tokio::sync::OwnedMutexGuard<()>,
    ) -> Result<GitOutcome, GitRefusal> {
        if caller.running {
            return Err(GitRefusal::Running);
        }
        let git = &self.git.for_worktree(worktree).await?;
        let listed = &project::settings(git, &worktree.layout(), worktree.folder()).await?;
        let hooks = hooks::of(caller.access, self.as_thread.as_ref(), (worktree, listed));
        trust::accepted(worktree, listed, hooks.as_ref())?;
        let allowed = matches!(
            request,
            PushRequest::Direct {
                default_branch_allowed: true
            }
        );
        let mut ready = ready(git, worktree, listed, allowed).await?;
        if !matches!(request, PushRequest::Direct { .. }) {
            // An earlier receipt cannot say what the remote has at confirmation time.
            ready.up_to_date = false;
            let settings = trust::digest(&trust::seen(worktree, listed, hooks.as_ref()));
            let mut reviews = self
                .push_reviews
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            match request {
                PushRequest::Preview => return Ok(reviews.prepare(worktree, settings, ready)),
                PushRequest::Confirm(review) => {
                    reviews.consume(review, worktree, (&settings, &ready))?;
                }
                PushRequest::Direct { .. } => {}
            }
        }
        drop(index);
        let pushed = send(git, worktree, (&ready, listed), hooks.as_ref()).await?;
        if !ready.up_to_date {
            remote::note_push(
                &self.home,
                worktree,
                (&ready.url, &ready.branch, &ready.commit),
            );
        }
        Ok(pushed)
    }
}

/// The checks of a push that need no network, from the status of the branch.
///
/// # Errors
/// The [`GitRefusal`] that the page shows as the reason.
pub fn allowed(status: &Status, default_branch_allowed: bool) -> Result<&str, GitRefusal> {
    let branch = status.branch.as_deref().ok_or(GitRefusal::DetachedHead)?;
    place::branch_name(branch)?;
    if !status.has_remote {
        return Err(GitRefusal::NoRemote);
    }
    if status.behind > 0 {
        return Err(GitRefusal::Behind);
    }
    if status.is_default_branch && !default_branch_allowed {
        return Err(GitRefusal::DefaultBranch);
    }
    Ok(branch)
}

/// A push that passed each check that needs no network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ready {
    remote: String,
    /// The URL as the repository has it; it can hold a credential, so it is never shown.
    url: String,
    /// The URL for the page, with no credential.
    shown: String,
    branch: String,
    commit: String,
    up_to_date: bool,
}

/// Refuses a URL that `git` would not reach over HTTPS or SSH: `ext::` and each other
/// `<program>::<address>` start a program of that name, and a path is a folder of this
/// computer whose hooks would run. `local` allows a path, for the tests.
///
/// # Errors
/// [`GitRefusal::Failed`] with the reason.
pub fn destination(url: &str, local: bool) -> Result<(), GitRefusal> {
    let by_scheme = ["https://", "http://", "ssh://"]
        .iter()
        .any(|scheme| url.starts_with(scheme));
    // `user@host:path`, as `ssh` reads it: a host, then one `:`, with no `/` before it.
    let host = url.split_once(':').map_or("", |(host, _)| host);
    let host_like = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@');
    let by_ssh = !host.is_empty()
        && !host.starts_with('-')
        && host.chars().all(host_like)
        && !url.contains("::")
        && !url.contains("://");
    let by_path = local && std::path::Path::new(url).is_absolute();
    if (by_scheme || by_ssh || by_path) && !url.chars().any(char::is_control) {
        Ok(())
    } else {
        Err(GitRefusal::Failed {
            said: "the remote of the repository is not an HTTPS or SSH address;                    Anima pushes to no other kind"
                .to_owned(),
        })
    }
}

/// Checks a push of the branch of the worktree and reads what it sends where. `listed` is the
/// configuration of the repository of the person as text.
///
/// # Errors
/// A [`GitRefusal`] from [`allowed`], for a branch that the runner did not make, for a
/// remote that is not allowed, or when the branch cannot be read.
pub async fn ready(
    git: &Git,
    worktree: &Worktree,
    listed: &[Setting],
    default_branch_allowed: bool,
) -> Result<Ready, GitRefusal> {
    let now = status::of(git, worktree, listed).await?;
    let branch = allowed(&now, default_branch_allowed)?.to_owned();
    // A push moves only a branch that the runner made for this thread (P12).
    if !worktree.owns(&branch) {
        return Err(GitRefusal::NotOurBranch);
    }
    let (remote, url) = status::remote(listed).ok_or(GitRefusal::NoRemote)?;
    destination(&url, git.local_remotes())?;
    let commit = own::tip(git, worktree).await?.commit;
    let commit = commit.ok_or(GitRefusal::NoCommits)?;
    // Only what the runner itself sent counts as pushed: the refs of the repository are
    // files that an agent can write.
    let sent = status::sent(git, worktree, (&url, &branch)).await;
    Ok(Ready {
        remote,
        shown: now.push_url.unwrap_or_default(),
        url,
        branch,
        up_to_date: sent.as_deref() == Some(commit.as_str()),
        commit,
    })
}

/// Pushes what [`ready`] found, from the Git folder of the runner to the URL itself: the
/// repository of the person is not asked, so no rewrite of a URL, no proxy, no helper and no
/// hook that is set there applies. The credentials are the ones that git finds for the person.
///
/// # Errors
/// The words of `git` when the push fails.
pub async fn send(
    git: &Git,
    worktree: &Worktree,
    (ready, listed): (&Ready, &[Setting]),
    hooks: Option<&Hooks<'_>>,
) -> Result<GitOutcome, GitRefusal> {
    let dir = worktree.folder();
    let pushed = |up_to_date, pre_push| GitOutcome::Pushed {
        remote: ready.remote.clone(),
        url: ready.shown.clone(),
        branch: ready.branch.clone(),
        up_to_date,
        pre_push,
    };
    if ready.up_to_date {
        return Ok(pushed(true, None));
    }
    let pre_push = if let Some(hooks) = hooks {
        let to = (ready.remote.as_str(), ready.shown.as_str());
        let what = (ready.branch.as_str(), ready.commit.as_str());
        if hooks.before_push(to, what).await? {
            PrePush::Passed
        } else {
            PrePush::NoHook
        }
    } else {
        PrePush::Skipped
    };
    git.output(transport(worktree, ready, listed)).await?;
    let sent = checkpoint::pushed_ref(&ready.url, &ready.branch);
    let keep = [
        "update-ref",
        "--no-deref",
        sent.as_str(),
        ready.commit.as_str(),
    ];
    git.output(Run::new(dir, keep)).await?;
    Ok(pushed(false, Some(pre_push)))
}

fn transport<'a>(worktree: &'a Worktree, ready: &Ready, listed: &[Setting]) -> Run<'a> {
    let target = format!("{}:refs/heads/{}", ready.commit, ready.branch);
    // The program at the remote is the one of git; no tag, no submodule and no option goes
    // with the branch, and the remote is asked for nothing first.
    let push = [
        "-c",
        "push.recurseSubmodules=no",
        "-c",
        "push.followTags=false",
        "-c",
        "push.negotiate=false",
        "-c",
        "push.pushOption=",
        "-c",
        "http.followRedirects=false",
        "-c",
        "protocol.git.allow=never",
        "push",
        "--receive-pack=git-receive-pack",
        "--",
        THERE,
        target.as_str(),
    ];
    // A push needs the history, which only the repository of the person has; the remote
    // checks each object that it gets.
    let mut push = Run::new(worktree.folder(), push)
        .for_the_person()
        .with_time(REMOTE_TIME)
        // Pin the URL shown for consent. Keep login helpers from the settings we already read.
        .with_env("GIT_CONFIG_NOSYSTEM", "1")
        .with_env("GIT_CONFIG_GLOBAL", "/dev/null")
        // In the environment: a URL can hold a credential, and each user reads arguments.
        .with_setting(&format!("remote.{THERE}.url"), &ready.url);
    for (key, value) in settings::push_auth(listed) {
        push = push.with_setting(key, value);
    }
    push
}

/// The name of the remote of one push in the configuration of that run alone.
const THERE: &str = "anima-push";

#[cfg(test)]
mod tests {
    use super::*;

    fn branch(name: &str) -> Status {
        Status {
            branch: Some(name.to_owned()),
            default_branch: Some("main".to_owned()),
            is_default_branch: name == "main",
            has_remote: true,
            ..Status::default()
        }
    }

    #[test]
    fn a_push_is_refused_for_each_state_that_cannot_be_pushed() {
        assert_eq!(
            allowed(&branch("anima/1234abcd"), false),
            Ok("anima/1234abcd")
        );
        let detached = Status {
            branch: None,
            ..branch("x")
        };
        assert_eq!(allowed(&detached, true), Err(GitRefusal::DetachedHead));
        let alone = Status {
            has_remote: false,
            ..branch("x")
        };
        assert_eq!(allowed(&alone, true), Err(GitRefusal::NoRemote));
        let behind = Status {
            behind: 1,
            ..branch("x")
        };
        assert_eq!(allowed(&behind, true), Err(GitRefusal::Behind));
    }

    #[test]
    fn the_default_branch_is_pushed_only_with_a_yes_of_its_own() {
        assert_eq!(
            allowed(&branch("main"), false),
            Err(GitRefusal::DefaultBranch)
        );
        assert_eq!(allowed(&branch("main"), true), Ok("main"));
    }

    #[test]
    fn only_an_https_or_ssh_address_is_a_place_to_push_to() {
        for good in [
            "https://github.com/ada/engine.git",
            "ssh://git@github.com/ada/engine.git",
            "ssh://[::1]:22/ada/engine.git",
            "git@github.com:ada/engine.git",
            "host:path/engine.git",
        ] {
            assert_eq!(destination(good, false), Ok(()), "{good}");
        }
        for bad in [
            "ext::sh -c 'touch RAN'",
            "fd::3",
            "evil::https://github.com/ada/engine.git",
            "/home/ada/engine.git",
            "file:///home/ada/engine.git",
            "git://github.com/ada/engine.git",
            "../engine.git",
            "-oProxyCommand=evil:x",
            "",
        ] {
            assert!(destination(bad, false).is_err(), "{bad}");
        }
        assert_eq!(destination("/home/ada/engine.git", true), Ok(()));
    }
}
