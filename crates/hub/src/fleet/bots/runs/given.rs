//! The trigger that a run takes, and what the hub hands it (THR-265, THR-269; TH198, finding 2):
//! the oldest waiting trigger of the bot whose item, read again from GitHub, nobody edited since
//! the gate read it. An edited or a gone item starts nothing; its trigger waits until the hub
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
    forge::{Item, Repository, Wanted},
};

/// A trigger that can become a run, with its repository and, for an event with text, its item.
pub(super) struct Picked {
    pub trigger: Waiting,
    pub repository: Repository,
    pub item: Option<Item>,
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
                item: None,
            }));
        };
        match running.forge.item(repository_id, wanted).await {
            Err(_) => return Ok(None),
            Ok(Some(item)) if choice::unedited(&item) => {
                return Ok(Some(Picked {
                    trigger,
                    repository,
                    item: Some(item),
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
    let given = (picked.item.as_ref()).map(|item| Given {
        header,
        text: &item.text,
    });
    let opening = (
        bot.definition.instructions.as_str(),
        trigger.kind,
        trigger.reference.as_str(),
    );
    compose::prompt(opening, given.as_ref(), mark, fits)
}
