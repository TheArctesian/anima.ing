/**
 * The form of a bot (THR-261 to THR-266, THR-272): what the person fills in, its checks, and the K1 `BotInput` that
 * `makeBot` and `changeBot` take. Pure: the time zone comes in as a parameter.
 */
import type { BotEventKind, BotWeekday } from '$lib/hub/generated/graphql';
import type { AgentThreadLaunchProgram, Bot, BotChoices, BotInput } from '../api';
import { WEEKDAYS } from '../words';

export type ScheduleMode = 'none' | 'time' | 'every';

export interface BotDraft {
  name: string;
  program: AgentThreadLaunchProgram;
  projectId: string;
  repositoryId: string;
  /** `hub`, or the device ID of a node. */
  place: string;
  folder: string;
  instructions: string;
  mode: ScheduleMode;
  time: string;
  days: BotWeekday[];
  everyHours: number;
  timeZone: string;
  events: BotEventKind[];
  workers: number;
}

export type DraftField = 'name' | 'project' | 'repository' | 'place' | 'instructions' | 'schedule' | 'workers';
export type DraftRead = { readonly ok: true; readonly input: BotInput } | { readonly ok: false; readonly errors: Partial<Record<DraftField, string>> };

const NAME = /^[a-z][a-z0-9-]{0,31}$/;
const TIME = /^([01][0-9]|2[0-3]):[0-5][0-9]$/;
const MOST_INSTRUCTIONS = 20_000;
/** A control character other than a line end and a tab (K1 `Bot.instructions`). */
// eslint-disable-next-line no-control-regex -- the rule of K1 names these characters
const CONTROL = /[\u0000-\u0008\u000B-\u001F\u007F]/;

export function emptyDraft(zone: string): BotDraft {
  return { name: '', program: 'claude_code', projectId: '', repositoryId: '', place: 'hub', folder: '', instructions: '', mode: 'time', time: '09:00', days: [...WEEKDAYS.slice(0, 5)], everyHours: 6, timeZone: zone, events: [], workers: 2 };
}

export function draftOf(bot: Bot, zone: string): BotDraft {
  const schedule = bot.schedule;
  const mode: ScheduleMode = schedule === null ? 'none' : schedule.everyHours === null ? 'time' : 'every';
  return {
    name: bot.name, program: bot.program, projectId: bot.projectId, repositoryId: bot.repositoryId,
    place: bot.place.deviceId ?? 'hub', folder: bot.place.folder ?? '', instructions: bot.instructions, mode,
    time: schedule?.time ?? '09:00', days: schedule === null || schedule.days.length === 0 ? [...WEEKDAYS.slice(0, 5)] : [...schedule.days],
    everyHours: schedule?.everyHours ?? 6, timeZone: schedule?.timeZone ?? zone, events: [...bot.events], workers: bot.workers,
  };
}

function scheduleError(draft: BotDraft): string | undefined {
  if (draft.mode === 'none') return draft.events.length === 0 ? 'Give a schedule or an event of GitHub: a bot needs a trigger.' : undefined;
  if (draft.timeZone.trim() === '') return 'Give a time zone.';
  if (draft.mode === 'every') return Number.isInteger(draft.everyHours) && draft.everyHours >= 1 && draft.everyHours <= 168 ? undefined : 'Every 1 to 168 hours.';
  if (!TIME.test(draft.time)) return 'Write the time as HH:MM, for example 09:00.';
  return draft.days.length === 0 ? 'Choose one day or more.' : undefined;
}

function instructionsError(text: string): string | undefined {
  if (text.trim() === '') return 'Write what the bot does at each run.';
  if (text.length > MOST_INSTRUCTIONS) return `At most ${MOST_INSTRUCTIONS.toLocaleString('en-US')} characters.`;
  return CONTROL.test(text) ? 'Remove the control characters: only line ends and tabs may stay.' : undefined;
}

function errorsOf(draft: BotDraft): Partial<Record<DraftField, string>> {
  const errors: Partial<Record<DraftField, string | undefined>> = {
    name: NAME.test(draft.name) ? undefined : '1 to 32 lower-case letters, digits and hyphens, with a letter first.',
    project: draft.projectId === '' ? 'Choose a project.' : undefined,
    repository: draft.repositoryId === '' ? 'Choose a repository of the project.' : undefined,
    place: draft.place !== 'hub' && draft.folder === '' ? 'Choose a folder that the node offers for this program and repository.' : undefined,
    instructions: instructionsError(draft.instructions),
    schedule: scheduleError(draft),
    workers: Number.isInteger(draft.workers) && draft.workers >= 0 ? undefined : 'Give 0 or more workers.',
  };
  return Object.fromEntries(Object.entries(errors).filter((entry): entry is [DraftField, string] => entry[1] !== undefined));
}

/** The input of `makeBot` and `changeBot`, or the words of each field that is wrong. */
export function inputOf(draft: BotDraft): DraftRead {
  const errors = errorsOf(draft);
  if (Object.keys(errors).length > 0) return { ok: false, errors };
  const zone = draft.timeZone.trim();
  const schedule = draft.mode === 'none' ? null : draft.mode === 'every' ? { everyHours: draft.everyHours, timeZone: zone } : { time: draft.time, days: WEEKDAYS.filter((day) => draft.days.includes(day)), timeZone: zone };
  return {
    ok: true,
    input: {
      name: draft.name, program: draft.program, projectId: draft.projectId, repositoryId: draft.repositoryId,
      place: draft.place === 'hub' ? null : { deviceId: draft.place, folder: draft.folder },
      instructions: draft.instructions, schedule, events: [...draft.events], workers: draft.workers,
    },
  };
}

type Project = BotChoices['projects']['edges'][number]['node'];
type Target = BotChoices['agentThreadStartTargets'][number];

/** The repositories that a bot may name: those of the project that are not archived and not gone. */
export function repositoriesOf(projects: readonly Project[], projectId: string): Project['repositories'] {
  return projects.find((project) => project.id === projectId)?.repositories.filter((repository) => !repository.archived && !repository.gone) ?? [];
}

/** A start target names a repository as host/owner/name; a repository of a project is owner/name. */
function sameRepository(target: Target, fullName: string): boolean {
  return target.project === fullName || target.project.endsWith(`/${fullName}`);
}

/** The nodes that offered a folder for this program and repository (TH33), each one time. */
export function nodesFor(targets: readonly Target[], program: AgentThreadLaunchProgram, fullName: string | undefined): readonly string[] {
  if (fullName === undefined) return [];
  return [...new Set(targets.filter((target) => target.program === program && sameRepository(target, fullName)).map((target) => target.device))];
}

/** The folders that `device` offered for this program and repository (K1 `BotPlaceInput`). */
export function foldersFor(targets: readonly Target[], device: string, program: AgentThreadLaunchProgram, fullName: string | undefined): readonly string[] {
  if (fullName === undefined) return [];
  return [...new Set(targets.filter((target) => target.device === device && target.program === program && sameRepository(target, fullName)).map((target) => target.folder))];
}
