//! Records a pull request of an owned branch without issuing a forge request from the runner.

use std::io;
use std::path::PathBuf;

use agent_threads::git::pull_request::{Context, Head, Link, Operation};
use agent_threads::git::{GitOutcome, GitRefusal};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::place::{Worktree, own};
use super::push::pull_request::github_repository;
use super::run::{Git, folder::FolderId, hooks};
use super::{Caller, Engine, project, status, trust};

const RECORD: &str = "linked-pull-request.json";

#[derive(Deserialize, Serialize)]
struct Recorded {
    destination: String,
    identity: Option<FolderId>,
    link: Link,
}

impl Engine {
    pub(super) async fn recorded_pull_request(
        &self,
        caller: Caller,
        worktree: &Worktree,
        operation: Operation,
    ) -> Result<GitOutcome, GitRefusal> {
        let raw = self.home.read_state(&path(worktree)).map_err(failed)?;
        if raw.is_none()
            && matches!(
                operation,
                Operation::Read {
                    only_if_linked: true
                }
            )
        {
            return Ok(GitOutcome::RecordedPullRequest { context: None });
        }

        let git = self.git.for_worktree(worktree).await?;
        let listed = project::settings(&git, &worktree.layout(), worktree.folder()).await?;
        let hooks = hooks::of(caller.access, self.as_thread.as_ref(), (worktree, &listed));
        trust::accepted(worktree, &listed, hooks.as_ref())?;
        let (_, url) = status::remote(&listed).ok_or(GitRefusal::NoRemote)?;
        let head = head(&git, worktree, &url).await?;
        let destination = crate::model::fetch::hex(&Sha256::digest(url.as_bytes()));
        let identity = worktree.record().folder_id;
        let saved = raw
            .map(|bytes| {
                serde_json::from_slice::<Recorded>(&bytes)
                    .map_err(io::Error::from)
                    .map_err(failed)
            })
            .transpose()?
            .filter(|saved| saved.matches(&head, &destination, identity));
        let linked = match operation {
            Operation::Read { .. } => saved.map(|saved| saved.link),
            Operation::Attach { link } => {
                if !matches_head(&link, &head) {
                    return Err(changed());
                }
                let record = Recorded {
                    destination,
                    identity,
                    link,
                };
                let bytes = serde_json::to_vec(&record)
                    .map_err(io::Error::from)
                    .map_err(failed)?;
                self.home
                    .write_state(&path(worktree), &bytes)
                    .map_err(failed)?;
                Some(record.link)
            }
            Operation::Detach { expected, number } => {
                if expected != head || !saved.is_some_and(|old| old.link.number == number) {
                    return Err(changed());
                }
                self.home.remove_state(&path(worktree)).map_err(failed)?;
                None
            }
        };
        Ok(GitOutcome::RecordedPullRequest {
            context: Some(Box::new(Context { head, linked })),
        })
    }
}

impl Recorded {
    fn matches(&self, head: &Head, destination: &str, identity: Option<FolderId>) -> bool {
        self.destination == destination
            && self.identity == identity
            && self.link.expected.repository == head.repository
            && self.link.expected.branch == head.branch
    }
}

async fn head(git: &Git, worktree: &Worktree, url: &str) -> Result<Head, GitRefusal> {
    let repository = github_repository(url).ok_or(GitRefusal::UnknownForge)?;
    let tip = own::tip(git, worktree).await?;
    let branch = tip.branch.ok_or(GitRefusal::DetachedHead)?;
    if !worktree.owns(&branch) {
        return Err(GitRefusal::NotOurBranch);
    }
    let commit = tip.commit.ok_or(GitRefusal::NoCommits)?;
    Ok(Head {
        repository,
        branch,
        commit,
    })
}

fn matches_head(link: &Link, head: &Head) -> bool {
    link.expected == *head
        && (1..=2_147_483_647).contains(&link.number)
        && !link.project_repository.is_empty()
        && link.project_repository.len() <= 128
        && link
            .project_repository
            .bytes()
            .all(|byte| byte.is_ascii_graphic())
}

fn path(worktree: &Worktree) -> PathBuf {
    worktree.record().own.join(RECORD)
}

fn changed() -> GitRefusal {
    GitRefusal::Failed {
        said: "The linked pull request or the worktree head changed. Refresh and try again.".into(),
    }
}

fn failed(_: io::Error) -> GitRefusal {
    GitRefusal::Failed {
        said: "The linked pull request record could not be accessed.".into(),
    }
}
