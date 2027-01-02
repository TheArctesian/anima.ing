//! The K1 types of a bot (contracts/schema.graphql; TH188, R-768) and their mapping from
//! the record.

use async_graphql::{ID, InputObject, MaybeUndefined, SimpleObject};
use chrono::{DateTime, Utc};

use super::super::{
    definition::{Draft, DraftSchedule},
    hub_load_warning,
    model::{
        Bot as Record, EventKind, PauseCause, Place, Program, Reason, RunReason, Schedule, State,
        Terms, Trigger, TriggerKind, TriggerOutcome, WORKER_CAUTION, Weekday, When,
    },
    schedule::planned,
};
use crate::{fleet::agent_threads::graphql::LaunchProgram, paging::PageEnd};

pub(super) const fn launch_program(program: Program) -> LaunchProgram {
    match program {
        Program::ClaudeCode => LaunchProgram::ClaudeCode,
        Program::Codex => LaunchProgram::Codex,
    }
}

pub(super) const fn program(program: LaunchProgram) -> Program {
    match program {
        LaunchProgram::ClaudeCode => Program::ClaudeCode,
        LaunchProgram::Codex => Program::Codex,
    }
}

fn id<T: ToString>(value: &T) -> ID {
    ID(value.to_string())
}

/// A standing agent of Code (THR-261).
#[derive(SimpleObject)]
pub(super) struct Bot {
    id: ID,
    name: String,
    handle: String,
    program: LaunchProgram,
    local_model: Option<String>,
    project_id: ID,
    repository_id: ID,
    place: BotPlace,
    /// The account of the hub that the bot names; null for the default (THR-342).
    account: Option<ID>,
    instructions: String,
    schedule: Option<BotSchedule>,
    events: Vec<EventKind>,
    askers: Vec<BotAsker>,
    workers: i32,
    worker_caution: i32,
    state: State,
    reason: Option<Reason>,
    reason_until: Option<DateTime<Utc>>,
    next_at: Option<DateTime<Utc>>,
    upcoming: Vec<DateTime<Utc>>,
    active_run: Option<ID>,
    active_workers: i32,
    skipped_while_paused: i32,
    pause_cause: Option<PauseCause>,
    pause_reason: Option<RunReason>,
    terms: Option<BotTerms>,
    hub_load_warning: bool,
    revision: i32,
    created_at: DateTime<Utc>,
    changed_at: DateTime<Utc>,
}

/// The facts of a node and of an account (`reasonUntil`) and the workers of a run are TH193:
/// until it lands, a bot shows none.
impl Bot {
    /// The bot as K1 shows it at `now`, on a hub that is small or not (THR-290), with the next
    /// times of its schedule (TH190).
    pub(super) fn shown(bot: Record, (small_hub, now): (bool, DateTime<Utc>)) -> Self {
        let (state, reason) = bot.state();
        let upcoming = planned(&bot, now);
        let handle = bot.handle();
        let hub_load_warning = hub_load_warning(&bot, small_hub);
        let definition = bot.definition;
        Self {
            id: id(&bot.id),
            name: definition.name,
            handle,
            program: launch_program(definition.program),
            local_model: definition.local_model,
            project_id: id(&definition.project),
            repository_id: id(&definition.repository),
            place: (&definition.place).into(),
            account: definition.account.as_ref().map(id),
            instructions: definition.instructions,
            schedule: definition.schedule.map(Into::into),
            events: definition.events,
            askers: (bot.askers.into_iter())
                .map(|asker| BotAsker {
                    account: id(&asker.account),
                    login: asker.login,
                })
                .collect(),
            workers: definition.workers,
            worker_caution: WORKER_CAUTION,
            state,
            reason,
            reason_until: None,
            next_at: upcoming.first().copied(),
            upcoming,
            active_run: bot.active_run.map(|value| id(&value)),
            active_workers: 0,
            skipped_while_paused: bot.skipped_while_paused,
            pause_cause: bot.hub_pause.map(|pause| pause.cause),
            pause_reason: bot.hub_pause.and_then(|pause| pause.last),
            terms: bot.terms.map(Into::into),
            hub_load_warning,
            revision: bot.revision,
            created_at: bot.created_at,
            changed_at: bot.changed_at,
        }
    }
}

/// Where a run goes (THR-264).
#[derive(SimpleObject)]
pub(super) struct BotPlace {
    /// Each run goes to the least busy machine that can take it (THR-291).
    any_device: bool,
    device_id: Option<ID>,
    folder: Option<String>,
}

impl From<&Place> for BotPlace {
    fn from(place: &Place) -> Self {
        let (device, folder, any_device) = place.parts();
        Self {
            any_device,
            device_id: device.as_ref().map(id),
            folder: folder.map(str::to_owned),
        }
    }
}

/// A time of day on days of the week, or an interval (THR-266).
#[derive(SimpleObject)]
pub(super) struct BotSchedule {
    time: Option<String>,
    days: Vec<Weekday>,
    every_hours: Option<i32>,
    time_zone: String,
}

impl From<Schedule> for BotSchedule {
    fn from(schedule: Schedule) -> Self {
        let (time, days, every_hours) = match schedule.when {
            When::At { time, days } => (Some(time), days, None),
            When::Every { hours } => (None, Vec::new(), Some(hours)),
        };
        Self {
            time,
            days,
            every_hours,
            time_zone: schedule.time_zone,
        }
    }
}

/// One account of "Who may ask".
#[derive(SimpleObject)]
pub(super) struct BotAsker {
    account: ID,
    login: Option<String>,
}

/// The confirmation of THR-273.
#[derive(SimpleObject)]
pub(super) struct BotTerms {
    confirmed_at: DateTime<Utc>,
    revision: i32,
    program: LaunchProgram,
    place: BotPlace,
}

impl From<Terms> for BotTerms {
    fn from(terms: Terms) -> Self {
        Self {
            confirmed_at: terms.at,
            revision: terms.revision,
            program: launch_program(terms.program),
            place: (&terms.place).into(),
        }
    }
}

/// What one trigger did.
#[derive(SimpleObject)]
pub(super) struct BotTrigger {
    id: ID,
    bot: ID,
    kind: TriggerKind,
    reference: String,
    repository_id: Option<ID>,
    author: Option<ID>,
    author_login: Option<String>,
    at: DateTime<Utc>,
    outcome: TriggerOutcome,
    reason: Option<Reason>,
    thread: Option<ID>,
}

impl From<Trigger> for BotTrigger {
    fn from(trigger: Trigger) -> Self {
        Self {
            id: id(&trigger.id),
            bot: id(&trigger.bot),
            kind: trigger.kind,
            reference: trigger.reference,
            repository_id: trigger.repository.map(|value| id(&value)),
            author: trigger.author.map(|value| id(&value)),
            author_login: trigger.author_login,
            at: trigger.at,
            outcome: trigger.outcome,
            reason: trigger.reason,
            thread: trigger.thread.map(|value| id(&value)),
        }
    }
}

#[derive(SimpleObject)]
pub(super) struct BotTriggerPage {
    pub(super) nodes: Vec<BotTrigger>,
    pub(super) page_info: PageEnd,
}

/// The whole definition of a bot: what makeBot and changeBot take.
#[derive(InputObject)]
pub(super) struct BotInput {
    name: String,
    program: LaunchProgram,
    local_model: Option<String>,
    project_id: ID,
    repository_id: ID,
    place: Option<BotPlaceInput>,
    #[graphql(default)]
    any_device: bool,
    /// An account of the hub (THR-342); null for the default of the program. Not with a computer. Left
    /// out in a change, the bot keeps its account while its program and its place can use it.
    pub(super) account: MaybeUndefined<ID>,
    instructions: String,
    schedule: Option<BotScheduleInput>,
    #[graphql(default)]
    events: Vec<EventKind>,
    workers: i32,
}

#[derive(InputObject)]
pub(super) struct BotPlaceInput {
    device_id: ID,
    folder: String,
}

#[derive(InputObject)]
pub(super) struct BotScheduleInput {
    time: Option<String>,
    days: Option<Vec<Weekday>>,
    every_hours: Option<i32>,
    time_zone: String,
}

impl From<BotInput> for Draft {
    fn from(input: BotInput) -> Self {
        Self {
            name: input.name,
            program: program(input.program),
            local_model: input.local_model,
            project: input.project_id.0,
            repository: input.repository_id.0,
            place: input.place.map(|place| (place.device_id.0, place.folder)),
            any_device: input.any_device,
            account: input.account.take().map(|account| account.0),
            instructions: input.instructions,
            schedule: input.schedule.map(|schedule| DraftSchedule {
                time: schedule.time,
                days: schedule.days,
                every_hours: schedule.every_hours,
                time_zone: schedule.time_zone,
            }),
            events: input.events,
            workers: input.workers,
        }
    }
}
