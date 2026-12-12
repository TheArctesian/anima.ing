//! The poller of the sources that follow a branch (R-760): every five minutes it
//! reads the head of each branch, and a newer commit is checked and then applied, held or kept
//! waiting by the commit that was read, never by the branch name.

use std::{collections::BTreeSet, sync::Arc, time::Duration};

use sqlx::PgPool;
use tokio::{task::JoinHandle, time::MissedTickBehavior};

use super::{
    Error,
    applying::{self, By, Parts},
    model::{Checked, Follow, Source},
    reading::{self, Unread},
    store,
    verdict::{Newer, Verdict, verdict},
};
use crate::{
    clock::Clock,
    engine::{
        extensions::{self, PROJECTS},
        sources::Scheduling,
    },
    fleet::{credentials::Vault, events::Bus},
    work::projects::forge,
};

/// How often the hub reads the head of each followed branch.
pub const FOLLOW_EVERY: Duration = Duration::from_secs(300);
/// The most sources one round checks; the rest wait for the next round, oldest check first.
const MOST_EACH_ROUND: i64 = 200;
/// Fixed words for a repository that cannot be read now (not READY, gone or left out).
const NO_ACCESS: &str = "The repository cannot be read now.";

/// What the poller needs of the hub.
pub struct Following {
    pub db: PgPool,
    pub bus: Bus,
    pub clock: Arc<dyn Clock>,
    pub vault: Vault,
    pub scheduling: Scheduling,
}

/// Starts the poller.
#[must_use]
pub fn follow_sources(following: Following) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(FOLLOW_EVERY);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticks.tick().await;
            if let Err(error) = following.round().await {
                tracing::warn!(%error, "the application sources were not checked");
            }
        }
    })
}

impl Following {
    async fn round(&self) -> Result<(), Error> {
        if extensions::require_on(&self.db, PROJECTS).await.is_err() {
            return Ok(());
        }
        for source in store::followed(&self.db, MOST_EACH_ROUND).await? {
            if let Err(error) = self.check(&source).await {
                tracing::warn!(%error, application = %source.application,
                    "an application source was not checked");
            }
        }
        Ok(())
    }

    fn parts(&self) -> Parts<'_> {
        Parts {
            db: &self.db,
            bus: &self.bus,
            vault: &self.vault,
            clock: self.clock.as_ref(),
        }
    }

    async fn note(&self, source: &Source, found: Checked) -> Result<(), Error> {
        let at = (source.application, source.commit.as_str());
        Ok(store::checked(&self.db, at, &found, self.clock.now()).await?)
    }

    /// The same commit and reason still wait, with the newest problem.
    fn still(source: &Source, problem: Option<&'static str>) -> Checked {
        Checked {
            pending: source.pending.clone(),
            held: source.held,
            problem,
        }
    }

    async fn check(&self, source: &Source) -> Result<(), Error> {
        let Some(branch) = source.branch.as_deref() else {
            return Ok(());
        };
        if !applying::installed(&self.db, source).await? {
            return Ok(());
        }
        let Ok(target) = forge::reached(&self.db, source.repository).await else {
            return self
                .note(source, Self::still(source, Some(NO_ACCESS)))
                .await;
        };
        let s = &self.scheduling;
        let head = match reading::head(s, &target, branch).await {
            Ok(head) => head,
            Err(unread) => {
                return self
                    .note(source, Self::still(source, Some(unread.words())))
                    .await;
            }
        };
        if head == source.commit {
            return self.note(source, Checked::default()).await;
        }
        let decided = source.held.is_some() || source.follow != Follow::Auto;
        if decided && source.pending.as_deref() == Some(head.as_str()) {
            return self.note(source, Self::still(source, None)).await;
        }
        match self.newer(source, &target, &head).await {
            Ok((Verdict::Apply, Some(text))) => {
                applying::at_commit(self.parts(), source, (&head, text), By::Hub)
                    .await
                    .map(drop)
            }
            Ok((Verdict::Unchanged, _)) => self.note(source, Checked::default()).await,
            Ok((Verdict::Hold(why), _)) => {
                let found = Checked {
                    pending: Some(head),
                    held: Some(why),
                    problem: None,
                };
                self.note(source, found).await
            }
            Ok((Verdict::Wait | Verdict::Apply, _)) => {
                let found = Checked {
                    pending: Some(head),
                    ..Checked::default()
                };
                self.note(source, found).await
            }
            Err(unread) => {
                self.note(source, Self::still(source, Some(unread.words())))
                    .await
            }
        }
    }

    /// The verdict on the commit `head`, with the file text when it was read.
    async fn newer(
        &self,
        source: &Source,
        target: &forge::Target,
        head: &str,
    ) -> Result<(Verdict, Option<reading::FetchedCompose>), Unread> {
        let s = &self.scheduling;
        let ancestry = reading::ancestry(s, target, (&source.commit, head)).await?;
        let text = match ancestry {
            provider_github::live::commits::Ancestry::Rewritten => None,
            _ => Some(reading::file_at(s, target, (&source.path, head)).await?),
        };
        let rules_pass = match &text {
            Some(fetched) => self.passes(source, &fetched.text).await,
            None => false,
        };
        let found = {
            let referenced = text.as_ref().map_or_else(BTreeSet::new, |fetched| {
                compose_rules::referenced(&fetched.text)
            });
            let newer = Newer {
                ancestry,
                applied: &source.variables,
                referenced: &referenced,
                rules_pass,
            };
            verdict(source.follow, &newer)
        };
        Ok((found, text))
    }

    /// Whether `text` passes the Compose rules with the operator's environment file.
    async fn passes(&self, source: &Source, text: &str) -> bool {
        let Ok(environment) = applying::opened(&self.vault, source) else {
            return false;
        };
        let text = text.to_owned();
        tokio::task::spawn_blocking(move || {
            let environment = environment
                .as_ref()
                .map_or(Ok(""), |file| std::str::from_utf8(file.expose()));
            environment
                .is_ok_and(|environment| compose_rules::published(&text, environment).is_ok())
        })
        .await
        .unwrap_or(false)
    }
}
