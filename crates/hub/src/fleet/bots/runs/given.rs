//! The trigger that a run takes, and what the hub hands it (THR-265, THR-269; TH198, finding 2):
//! the oldest waiting trigger of the bot whose issue or comment, read again from GitHub, nobody edited since
//! the gate read it. An edited or a gone issue or comment starts nothing; its trigger waits until the hub
//! refuses it after 24 hours.

use super::super::{
    Error,
    events::{Header, Mark, may_ask},
    model::Bot,
    store::runs::{self as stored, Waiting},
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
            return Ok(Some(Picked {
                trigger,
                repository,
                posted: None,
            }));
        };
        match running.forge.posted(repository_id, wanted).await {
            Err(_) => return Ok(None),
            Ok(Some(posted)) if choice::unedited(&posted) => {
                return Ok(Some(Picked {
                    trigger,
                    repository,
                    posted: Some(posted),
                }));
            }
            Ok(_) => {}
        }
    }
    Ok(None)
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
