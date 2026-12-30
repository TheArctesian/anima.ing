//! The `bots` tools: read the bots of Code, and make, change, confirm, pause, resume, stop and
//! delete them (THR-281, TH195, the exception of MCP-006 for bots). No tool answers an approval
//! or a question of a run, changes "Who may ask" (THR-268, MCP-005), or reads, copies or names
//! the place of a sign-in (THR-264, MCP-004): the hub refuses those roots to a declared agent
//! as well. `run` waits for the hub (TH193). `import_preview` reads a repository or a link of
//! GitHub, never a local file or file text (MCP-006, TH222); `botExport` has no tool, as
//! `anima_bot_get` already returns the same definition. `draft` makes nothing and calls no root:
//! the card of the thread opens the form New bot with it (THR-295, TH233).

mod definition;
mod descriptions;
mod draft;
mod workstreams;

use rmcp::model::JsonObject;
use serde_json::{Value, json};

use self::definition::{ChangeInput, MakeInput, change_input, make_variables};
use self::descriptions::{
    BotInput, ConfirmInput, DeleteInput, ImportPreviewInput, OutcomeInput, RunsInput, TriggersInput,
};
use self::workstreams::WorkstreamTool;
use crate::bots::definition::base;
use crate::bots::documents::{
    BotChange, BotConfirm, BotDelete, BotMake, BotPause, BotResume, BotStop, BotTriggers,
    bot_change, bot_confirm, bot_delete, bot_pause, bot_resume, bot_stop, bot_triggers,
};
use crate::bots::import::{Origin, preview};
use crate::bots::read::{find, full};
use crate::bots::runs;
use crate::failure::Failure;
use crate::hub::Hub;
use crate::mcp::arguments::{confirmed, json, object, parse, short};
use crate::mcp::outcome::ToolError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotTool {
    List,
    Get,
    Triggers,
    Runs,
    ImportPreview,
    Draft,
    Make,
    Change,
    Confirm,
    Pause,
    Resume,
    Stop,
    Delete,
    Workstream(WorkstreamTool),
}

/// The fields of a bot that a list or an answer to a change shows.
const SUMMARY: [&str; 9] = [
    "id",
    "name",
    "handle",
    "program",
    "state",
    "reason",
    "revision",
    "workers",
    "activeRun",
];

impl BotTool {
    pub const ALL: [Self; 15] = [
        Self::List,
        Self::Get,
        Self::Triggers,
        Self::Runs,
        Self::ImportPreview,
        Self::Draft,
        Self::Make,
        Self::Change,
        Self::Confirm,
        Self::Pause,
        Self::Resume,
        Self::Stop,
        Self::Delete,
        Self::Workstream(WorkstreamTool::List),
        Self::Workstream(WorkstreamTool::Get),
    ];

    /// Runs the tool.
    ///
    /// # Errors
    /// [`ToolError`] for wrong arguments, an unknown bot, or the hub's refusal.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::List => list(hub).await,
            Self::Get => get(hub, arguments).await,
            Self::Triggers => triggers(hub, arguments).await,
            Self::Runs => bot_runs(hub, arguments).await,
            Self::ImportPreview => import_preview(hub, arguments).await,
            Self::Draft => draft::draft(&parse(arguments)?),
            Self::Make => make(hub, arguments).await,
            Self::Change => change(hub, arguments).await,
            Self::Confirm => confirm(hub, arguments).await,
            Self::Pause => pause(hub, arguments).await,
            Self::Resume => resume(hub, arguments).await,
            Self::Stop => stop(hub, arguments).await,
            Self::Delete => delete(hub, arguments).await,
            Self::Workstream(tool) => tool.call(hub, arguments).await,
        }
    }
}

/// A missing bot as a refusal the agent can act on.
fn lookup(failure: Failure) -> ToolError {
    match failure {
        Failure::NotFound { message, .. } => {
            ToolError::Refused(format!("{message} Call anima_bot_list for the bots."))
        }
        other => ToolError::Failed(other),
    }
}

fn bot_answer(bot: &impl serde::Serialize) -> Value {
    Value::Object(object([("bot", json(bot))]))
}

async fn list(hub: &Hub) -> Result<Value, ToolError> {
    let bots = hub
        .run::<crate::bots::documents::BotList>(crate::bots::documents::bot_list::Variables)
        .await?
        .bots;
    let bots: Vec<Value> = bots
        .iter()
        .map(|bot| short(json(bot), &SUMMARY, false))
        .collect();
    Ok(Value::Object(object([("bots", Value::Array(bots))])))
}

async fn get(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: BotInput = parse(arguments)?;
    let bot = full(hub, &input.bot).await.map_err(lookup)?;
    let mut shown = json(&bot);
    let instructions = shown
        .as_object_mut()
        .and_then(|fields| fields.remove("instructions"))
        .unwrap_or(Value::Null);
    Ok(Value::Object(object([
        ("bot", shown),
        ("instructions", instructions),
    ])))
}

async fn triggers(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: TriggersInput = parse(arguments)?;
    let bot = find(hub, &input.bot).await.map_err(lookup)?.id;
    let outcome = input.outcome.map(|outcome| match outcome {
        OutcomeInput::Started => bot_triggers::BotTriggerOutcome::STARTED,
        OutcomeInput::Waiting => bot_triggers::BotTriggerOutcome::WAITING,
        OutcomeInput::Skipped => bot_triggers::BotTriggerOutcome::SKIPPED,
        OutcomeInput::Refused => bot_triggers::BotTriggerOutcome::REFUSED,
        OutcomeInput::Missed => bot_triggers::BotTriggerOutcome::MISSED,
    });
    let variables = bot_triggers::Variables {
        bot,
        outcome,
        first: input.page.size(),
        after: input.page.after,
    };
    let page = hub.run::<BotTriggers>(variables).await?.bot_triggers;
    let next = (page.page_info.end_cursor).filter(|_| page.page_info.has_next_page);
    Ok(Value::Object(object([
        ("triggers", json(&page.nodes)),
        ("nextCursor", json(&next)),
    ])))
}

async fn bot_runs(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: RunsInput = parse(arguments)?;
    let query = runs::Query {
        bot: find(hub, &input.bot).await.map_err(lookup)?.id,
        result: input.result,
        first: input.page.size(),
        after: input.page.after,
    };
    let page = runs::page(hub, query).await?;
    let next = (page.page_info.end_cursor).filter(|_| page.page_info.has_next_page);
    Ok(Value::Object(object([
        ("runs", json(&page.nodes)),
        ("nextCursor", json(&next)),
    ])))
}

async fn import_preview(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ImportPreviewInput = parse(arguments)?;
    let origin = match (input.repository_id, input.link) {
        (Some(id), None) => Origin::Repository(id),
        (None, Some(link)) => Origin::Link(link),
        _ => {
            return Err(ToolError::Refused(
                "Give repositoryId or link, not both. Call anima_project_get for the \
                 repositories of a project."
                    .to_owned(),
            ));
        }
    };
    let answer = preview(hub, input.source, origin).await?;
    Ok(Value::Object(object([
        ("drafts", json(&answer.drafts)),
        ("skipped", json(&answer.skipped)),
    ])))
}

async fn make(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: MakeInput = parse(arguments)?;
    let variables = make_variables(&input)?;
    let answer = hub.run::<BotMake>(variables).await?;
    Ok(bot_answer(&answer.make_bot))
}

async fn change(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ChangeInput = parse(arguments)?;
    let bot = full(hub, &input.bot).await.map_err(lookup)?;
    let changed = change_input(&input, base(&bot))?;
    let variables = bot_change::Variables {
        id: bot.id,
        revision: bot.revision,
        input: changed,
    };
    let answer = hub.run::<BotChange>(variables).await?;
    Ok(bot_answer(&answer.change_bot))
}

async fn confirm(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ConfirmInput = parse(arguments)?;
    let bot = find(hub, &input.bot).await.map_err(lookup)?;
    let variables = bot_confirm::Variables {
        id: bot.id,
        revision: input.revision,
        hub_load: input.hub_load.unwrap_or(false),
    };
    let answer = hub.run::<BotConfirm>(variables).await?;
    Ok(bot_answer(&answer.confirm_bot_terms))
}

async fn pause(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: BotInput = parse(arguments)?;
    let id = find(hub, &input.bot).await.map_err(lookup)?.id;
    let answer = hub.run::<BotPause>(bot_pause::Variables { id }).await?;
    Ok(bot_answer(&answer.pause_bot))
}

async fn resume(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: BotInput = parse(arguments)?;
    let id = find(hub, &input.bot).await.map_err(lookup)?.id;
    let answer = hub.run::<BotResume>(bot_resume::Variables { id }).await?;
    Ok(bot_answer(&answer.resume_bot))
}

async fn stop(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: BotInput = parse(arguments)?;
    let id = find(hub, &input.bot).await.map_err(lookup)?.id;
    let answer = hub.run::<BotStop>(bot_stop::Variables { id }).await?;
    Ok(bot_answer(&answer.stop_bot))
}

async fn delete(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: DeleteInput = parse(arguments)?;
    let bot = find(hub, &input.bot).await.map_err(lookup)?;
    confirmed(&input.confirm, &bot.name, "bot")?;
    let variables = bot_delete::Variables {
        id: bot.id,
        confirm: input.confirm,
    };
    let answer = hub.run::<BotDelete>(variables).await?;
    Ok(json!({ "deleted": answer.delete_bot }))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// THR-281: the tools that the list of exclusions names do not exist.
    #[test]
    fn thr_281_no_tool_answers_a_run_sets_askers_or_touches_a_sign_in() {
        let names: HashSet<&str> = BotTool::ALL
            .iter()
            .map(|tool| tool.definition().name)
            .collect();
        for forbidden in [
            "anima_bot_askers",
            "anima_bot_set_askers",
            "anima_bot_askers_set",
            "anima_bot_approve",
            "anima_bot_answer",
            "anima_bot_run",
            "anima_bot_sign_in_list",
            "anima_bot_sign_in_copy",
            "anima_bot_sign_in_remove",
            "anima_agent_sign_in_copy",
            "anima_agent_sign_in_remove",
            "anima_hub_agent_sign_ins",
        ] {
            assert!(!names.contains(forbidden), "{forbidden} must not exist");
        }
        assert_eq!(names.len(), BotTool::ALL.len());
    }
}
