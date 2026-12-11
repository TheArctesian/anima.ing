//! Which events of the activity of one repository concern one bot (THR-267, OD-THR129): a
//! mention of its handle in a new comment or a new issue or pull request, its label added, a
//! failed workflow run, and an issue or a pull request that was opened (THR-294). Each event gets
//! a key from GitHub's numeric ID, a reference that the hub makes, and the numeric account that
//! asked (THR-268). Pure.

use chrono::{DateTime, TimeDelta, Utc};
use provider_github::live::activity::{
    Account, Comment, FailedRun, Labeled, Opened, PullSides, Thread,
};

use super::mention::mentions;
use crate::fleet::bots::model::{Bot, EventKind, TriggerKind};

/// The largest account ID that the hub keeps: 2^53 (K7, `bots.askers`).
const ACCOUNT_MAX: u64 = 1 << 53;
/// The longest login that the hub keeps.
const LOGIN_MAX: usize = 39;

/// What one repository did since the last read, as far as the hub read it. The comments and the
/// issues are only those created since the last read: an edit of an older one starts nothing.
#[derive(Clone, Debug, Default)]
pub(in crate::fleet::bots) struct Activity {
    pub comments: Vec<Comment>,
    pub opened: Vec<Opened>,
    pub labeled: Vec<Labeled>,
    pub failed: Vec<FailedRun>,
    /// The sides of the newest pull requests, read only for a bot that listens to an opened one.
    pub pulls: Vec<PullSides>,
    /// GitHub's numeric ID of the repository of the bot: the head of a failed run and both sides
    /// of an opened pull request must be it.
    pub repository: Option<u64>,
    /// An event before this time is not an event: [`HORIZON`] before the read. The hub forgets
    /// the key of a used event after it (TH198, finding 3), so an older one must not count again.
    pub horizon: DateTime<Utc>,
}

/// How long the hub keeps the key of a used event: an event older than this starts nothing.
pub(in crate::fleet::bots) const HORIZON: TimeDelta = TimeDelta::days(2);

/// Whether the text of a comment or an issue is the text that its author wrote: GitHub sets
/// `updated_at` later than `created_at` at an edit, and an account with write access can edit the
/// comment of a different account, while the REST list names only the author (TH198, finding 2).
/// So an edited item starts nothing, and the runner (TH193) uses an item only while this holds for
/// the copy that it reads, so its text is the text that the gate saw. A label or a reaction on an
/// issue also moves `updated_at`: such an issue starts nothing by its mention, which fails closed.
#[must_use]
pub(in crate::fleet::bots) fn unedited(
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
) -> bool {
    updated_at <= created_at
}

/// One event of GitHub for one bot. It holds no text of GitHub but the login, which is data
/// that is never compared (MCP-008).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::fleet::bots) struct Event {
    /// `comment:<id>`, `opened:<id>`, `label:<id>` or `run:<id>:<attempt>`.
    pub key: String,
    pub kind: TriggerKind,
    /// `issue#3`, `pull#12` or `run#123456`: made by the hub (THR-280).
    pub reference: String,
    /// The numeric account that asked: the author, the account that added the label, or the
    /// account that started the attempt of the failed run.
    pub asker: Option<i64>,
    pub asker_login: Option<String>,
    /// The head of a failed run, or a side of an opened pull request, is not in the repository
    /// (OD-THR129, THR-294).
    pub from_fork: bool,
    pub at: DateTime<Utc>,
}

fn reference(on: Thread) -> String {
    match on {
        Thread::Issue(number) => format!("issue#{number}"),
        Thread::Pull(number) => format!("pull#{number}"),
    }
}

/// The account ID as the hub keeps it; `None` for none or one that is out of range.
fn account_id(account: &Account) -> Option<i64> {
    account
        .id
        .filter(|id| (1..=ACCOUNT_MAX).contains(id))
        .and_then(|id| i64::try_from(id).ok())
}

/// A login of GitHub's shape, or `None`: letters, digits and single hyphens, with `[bot]` for
/// an App. Never a key of anything (THR-268).
fn login(account: &Account) -> Option<String> {
    let text = account.login.as_deref()?;
    let name = text.strip_suffix("[bot]").unwrap_or(text);
    let shaped = !name.is_empty()
        && name.len() <= LOGIN_MAX
        && !name.starts_with('-')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    shaped.then(|| text.to_owned())
}

fn asked(account: &Account) -> (Option<i64>, Option<String>) {
    (account_id(account), login(account))
}

/// Each event of `activity` for `bot`, oldest first. An event before the bot was made is not
/// its event.
pub(in crate::fleet::bots) fn events_for(bot: &Bot, activity: &Activity) -> Vec<Event> {
    let listens = |kind| bot.definition.events.contains(&kind);
    let born = bot.created_at.max(activity.horizon);
    let mut events = Vec::new();
    if listens(EventKind::Mention) {
        events.extend(mentioned(bot, activity, born));
    }
    if listens(EventKind::Label) {
        events.extend(labeled(bot, &activity.labeled, born));
    }
    if listens(EventKind::FailedWorkflowRun) {
        events.extend(failed(activity, born));
    }
    events.extend(opened(bot, activity, born));
    events.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.key.cmp(&b.key)));
    events
}

fn mentioned(bot: &Bot, activity: &Activity, born: DateTime<Utc>) -> Vec<Event> {
    let handle = bot.handle();
    let event = |key: String, on: Thread, author: &Account, at| {
        let (asker, asker_login) = asked(author);
        Event {
            key,
            kind: TriggerKind::Mention,
            reference: reference(on),
            asker,
            asker_login,
            from_fork: false,
            at,
        }
    };
    let comments = (activity.comments.iter())
        .filter(|c| c.created_at >= born && unedited(c.created_at, c.updated_at))
        .filter(|comment| mentions(&comment.body, &handle))
        .map(|c| event(format!("comment:{}", c.id), c.on, &c.author, c.created_at));
    let opened = (activity.opened.iter())
        .filter(|o| o.created_at >= born && unedited(o.created_at, o.updated_at))
        .filter(|opened| mentions(&opened.body, &handle))
        .map(|o| event(format!("opened:{}", o.id), o.on, &o.author, o.created_at));
    comments.chain(opened).collect()
}

fn labeled(bot: &Bot, labeled: &[Labeled], born: DateTime<Utc>) -> Vec<Event> {
    let label = format!("anima-{}", bot.definition.name);
    (labeled.iter())
        .filter(|added| added.created_at >= born && added.label.eq_ignore_ascii_case(&label))
        .map(|added| {
            let (asker, asker_login) = asked(&added.actor);
            Event {
                key: format!("label:{}", added.id),
                kind: TriggerKind::Label,
                reference: reference(added.on),
                asker,
                asker_login,
                from_fork: false,
                at: added.created_at,
            }
        })
        .collect()
}

fn failed(activity: &Activity, born: DateTime<Utc>) -> Vec<Event> {
    (activity.failed.iter())
        .filter(|run| run.updated_at >= born)
        .map(|run| {
            let (asker, asker_login) = asked(&run.started_by);
            let ours = activity.repository.is_some();
            let from_fork = !ours
                || run.head_repository != activity.repository
                || run.repository != activity.repository;
            Event {
                key: format!("run:{}:{}", run.id, run.attempt),
                kind: TriggerKind::FailedWorkflowRun,
                reference: format!("run#{}", run.id),
                asker,
                asker_login,
                from_fork,
                at: run.updated_at,
            }
        })
        .collect()
}

/// Whether the pull request `number` comes from a fork: its head or its base is not the repository
/// of the bot, or a side is gone. `None` when the page of sides does not name it.
fn pull_from_fork(activity: &Activity, number: u64) -> Option<bool> {
    let sides = (activity.pulls.iter()).find(|sides| sides.number == number)?;
    let ours = activity.repository.is_some();
    Some(
        !ours
            || sides.head_repository != activity.repository
            || sides.base_repository != activity.repository,
    )
}

/// Each issue and each pull request that was opened, for the kinds that `bot` listens to
/// (THR-294). The opening asks, so its author is the asker; a pull request from a fork is
/// refused, and one that the page of sides does not name starts nothing. An edited text is not
/// left out here: the runner reads it again and refuses it with `EDITED`, so the Home shows it.
/// The key is the key of a mention in the same text, so one opening starts at most one run.
fn opened(bot: &Bot, activity: &Activity, born: DateTime<Utc>) -> Vec<Event> {
    let listens = |kind| bot.definition.events.contains(&kind);
    (activity.opened.iter())
        .filter(|o| o.created_at >= born)
        .filter_map(|o| {
            let (kind, from_fork) = match o.on {
                Thread::Issue(_) if listens(EventKind::IssueOpened) => {
                    (TriggerKind::IssueOpened, false)
                }
                Thread::Pull(number) if listens(EventKind::PullRequestOpened) => (
                    TriggerKind::PullRequestOpened,
                    pull_from_fork(activity, number)?,
                ),
                Thread::Issue(_) | Thread::Pull(_) => return None,
            };
            let (asker, asker_login) = asked(&o.author);
            Some(Event {
                key: format!("opened:{}", o.id),
                kind,
                reference: reference(o.on),
                asker,
                asker_login,
                from_fork,
                at: o.created_at,
            })
        })
        .collect()
}
