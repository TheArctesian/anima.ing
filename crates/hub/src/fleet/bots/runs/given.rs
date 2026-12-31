//! The trigger that a run takes, and what the hub hands it (THR-265, THR-269; TH198, finding 2):
//! the oldest waiting trigger of the bot whose issue or comment, read again from GitHub, nobody edited since
//! the gate read it. An edited or a gone issue or comment starts nothing: the hub refuses its trigger
//! at once with `EDITED` (R-778).

mod leads;

use uuid::Uuid;

pub use self::leads::{LeadCause, Leads, LeadsFailed, Led};
use super::super::{
    Error,
    events::{Header, Mark, may_ask},
    model::{Bot, Place, Reason, TriggerKind, TriggerOutcome},
    store::{
        self,
        runs::{self as stored, Waiting},
    },
    trail,
};
use super::{
    Running, choice,
    compose::{self, Given},
    forge::{Posted, Repository, Wanted},
};

/// A trigger that can become a run, with its repository and, for an event with text, its issue or comment.
pub(super) struct Picked {
    pub trigger: Waiting,
    pub repository: Repository,
    pub posted: Option<Posted>,
    /// The run leads a workstream, for this cause.
    pub lead: Option<LeadCause>,
}

/// What a trigger of a kind that GitHub does not write can become now.
enum Own {
    Run(Option<LeadCause>),
    /// It starts nothing and waits no more.
    Closed(TriggerOutcome, Reason),
    /// The workstreams cannot say it now.
    Unread,
}

/// The oldest waiting trigger of `bot` that can start now; `None` when none waits, when none can
/// start, or when GitHub cannot be read now.
pub(super) async fn pick(running: &Running, bot: &Bot) -> Result<Option<Picked>, Error> {
    let waiting = stored::waiting(&mut *running.pool.acquire().await?, bot.id).await?;
    if waiting.is_empty() {
        return Ok(None);
    }
    let repository_id = bot.definition.repository;
    let Ok(repository) = running.forge.repository(repository_id).await else {
        return Ok(None);
    };
    for trigger in waiting {
        let wanted = (trigger.key.as_deref()).and_then(|key| Wanted::of(key, &trigger.reference));
        let Some(wanted) = wanted else {
            match own(running, bot, &trigger).await {
                Own::Run(lead) => {
                    return Ok(Some(Picked {
                        trigger,
                        repository,
                        posted: None,
                        lead,
                    }));
                }
                Own::Closed(outcome, reason) => {
                    close(running, bot, &trigger, (outcome, reason)).await?;
                    continue;
                }
                Own::Unread => return Ok(None),
            }
        };
        match running.forge.posted(repository_id, wanted).await {
            Err(_) => return Ok(None),
            Ok(Some(posted)) if choice::unedited(&posted) => {
                return Ok(Some(Picked {
                    trigger,
                    repository,
                    posted: Some(posted),
                    lead: None,
                }));
            }
            Ok(_) => {
                let edited = (TriggerOutcome::Refused, Reason::Edited);
                close(running, bot, &trigger, edited).await?;
            }
        }
    }
    Ok(None)
}

/// The workstream cause of a trigger that the hub wrote; `None` for an event of GitHub.
fn lead_cause(trigger: &Waiting) -> Option<LeadCause> {
    match trigger.kind {
        TriggerKind::Schedule => Some(LeadCause::Schedule),
        TriggerKind::Manual => Some(LeadCause::ByHand),
        // A reference that is no ID is of no workstream.
        TriggerKind::Workstream => Some(LeadCause::Workstream(
            trigger.reference.parse().unwrap_or(Uuid::nil()),
        )),
        _ => None,
    }
}

async fn own(running: &Running, bot: &Bot, trigger: &Waiting) -> Own {
    let Some(cause) = lead_cause(trigger) else {
        return Own::Run(None);
    };
    match running.leads.led(bot.id, cause).await {
        Err(_logged) => Own::Unread,
        Ok(Led::None) => Own::Run(None),
        Ok(Led::Gone | Led::NothingNew) => {
            Own::Closed(TriggerOutcome::Skipped, Reason::NothingChanged)
        }
        Ok(Led::Leads { .. }) if bot.definition.place == Place::Hub => {
            Own::Closed(TriggerOutcome::Refused, Reason::LeadNeedsComputer)
        }
        Ok(Led::Leads { .. }) => Own::Run(Some(cause)),
    }
}

/// Whether the oldest waiting trigger of `bot` starts a run of a lead, which only a computer can take
/// (WKS-049).
pub(super) async fn next_leads(running: &Running, bot: &Bot) -> Result<bool, Error> {
    let waiting = stored::waiting(&mut *running.pool.acquire().await?, bot.id).await?;
    let Some(first) = waiting.first() else {
        return Ok(false);
    };
    Ok(matches!(own(running, bot, first).await, Own::Run(Some(_))))
}

/// Ends the wait of `trigger` of `bot` with no run, with its audit entry: its issue or comment changed
/// after the gate read it, or a lead has nothing to do.
async fn close(
    running: &Running,
    bot: &Bot,
    trigger: &Waiting,
    verdict: (TriggerOutcome, Reason),
) -> Result<(), Error> {
    let mut tx = running.pool.begin().await?;
    let Some(locked) = store::get(&mut tx, bot.id, true).await? else {
        return Ok(());
    };
    if stored::close(&mut tx, bot.id, trigger.id, verdict).await? {
        let entry = trail::decided(&locked, (trigger.kind, &trigger.reference), verdict);
        super::audit(running, &mut tx, entry, running.clock.now()).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// The prompt of a run that leads a workstream, with the text of the workstreams, when it `fits`.
pub(super) fn lead_prompt(
    bot: &Bot,
    picked: &Picked,
    text: &str,
    fits: impl Fn(&str) -> bool,
) -> Option<String> {
    let trigger = &picked.trigger;
    let opening = compose::started_by(trigger.kind, &trigger.reference);
    let prompt = format!("{}\n\n{opening}\n\n{text}", bot.definition.instructions);
    fits(&prompt).then_some(prompt)
}

/// The prompt of the run of `picked`, with the fence of `mark`, when it `fits`.
pub(super) fn prompt(
    bot: &Bot,
    picked: &Picked,
    mark: &Mark,
    fits: impl Fn(&str) -> bool,
) -> Option<String> {
    let trigger = &picked.trigger;
    let header = Header {
        repository: &picked.repository.name,
        reference: &trigger.reference,
        author: trigger.author,
        author_login: trigger.author_login.as_deref(),
        on_list: may_ask(bot, trigger.author),
    };
    let given = (picked.posted.as_ref()).map(|posted| Given {
        header,
        text: &posted.text,
    });
    let opening = (
        bot.definition.instructions.as_str(),
        trigger.kind,
        trigger.reference.as_str(),
    );
    compose::prompt(opening, given.as_ref(), mark, fits)
}
